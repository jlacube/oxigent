//! Shared driver code: collects the pseudo-terminal output on a thread, answers the cursor
//! position query of ConPTY, waits for markers and prints one `RESULT` line per step.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Shared writer to the terminal input.
pub type SharedWriter = Arc<Mutex<Box<dyn Write + Send>>>;

/// Path of the probe binary next to the running driver.
pub fn probe_path() -> PathBuf {
    let me = std::env::current_exe().expect("current exe");
    let name = if cfg!(windows) { "probe.exe" } else { "probe" };
    me.with_file_name(name)
}

pub fn os() -> &'static str {
    std::env::consts::OS
}

/// Output collector over the terminal's output stream.
pub struct Output {
    rx: Receiver<Vec<u8>>,
    text: String,
    cursor: usize,
}

impl Output {
    /// Starts a reader thread. When the output asks for the cursor position (`ESC [ 6 n`, sent by
    /// ConPTY with `PSEUDOCONSOLE_INHERIT_CURSOR`), it answers `ESC [ 1 ; 1 R` on `writer`.
    pub fn spawn(mut reader: Box<dyn Read + Send>, writer: Option<SharedWriter>) -> Self {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let chunk = buf[..n].to_vec();
                        if let Some(w) = &writer {
                            if chunk.windows(4).any(|x| x == b"\x1b[6n") {
                                if let Ok(mut w) = w.lock() {
                                    let _ = w.write_all(b"\x1b[1;1R");
                                    let _ = w.flush();
                                }
                            }
                        }
                        if tx.send(chunk).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        Self {
            rx,
            text: String::new(),
            cursor: 0,
        }
    }

    /// Waits until `marker` appears after the previous match; returns the time taken.
    pub fn wait_for(&mut self, marker: &str, timeout: Duration) -> Option<Duration> {
        let started = Instant::now();
        loop {
            if let Some(pos) = self.text[self.cursor..].find(marker) {
                self.cursor += pos + marker.len();
                return Some(started.elapsed());
            }
            let left = timeout.checked_sub(started.elapsed())?;
            match self.rx.recv_timeout(left) {
                Ok(chunk) => self.text.push_str(&String::from_utf8_lossy(&chunk)),
                Err(_) => {
                    if self.text[self.cursor..].contains(marker) {
                        continue;
                    }
                    return None;
                }
            }
        }
    }

    /// Everything received so far, with control characters made visible.
    pub fn transcript(&mut self) -> String {
        while let Ok(chunk) = self.rx.try_recv() {
            self.text.push_str(&String::from_utf8_lossy(&chunk));
        }
        self.text
            .chars()
            .map(|c| match c {
                '\x1b' => "<ESC>".to_owned(),
                '\r' => "<CR>".to_owned(),
                '\n' => "<LF>\n".to_owned(),
                c if c.is_control() => format!("<{:02X}>", c as u32),
                c => c.to_string(),
            })
            .collect()
    }
}

/// Writes bytes to the terminal input.
pub fn send(writer: &SharedWriter, bytes: &[u8]) {
    let mut w = writer.lock().expect("writer lock");
    w.write_all(bytes).expect("write to terminal");
    w.flush().expect("flush terminal");
}

/// Prints one result line: `RESULT candidate=<c> os=<os> step=<step> ok=<bool> detail=<detail>`.
pub fn report(candidate: &str, step: &str, waited: Option<Duration>, detail: &str) -> bool {
    let ok = waited.is_some();
    let time = waited.map(|d| format!("{} ms", d.as_millis())).unwrap_or_else(|| "timeout".into());
    println!(
        "RESULT candidate={candidate} os={} step={step} ok={ok} time={time} detail={detail}",
        os()
    );
    ok
}

pub const STEP: Duration = Duration::from_secs(5);

/// win32-input-mode key event: `ESC [ Vk ; Sc ; Uc ; Kd ; Cs ; Rc _`.
pub fn win32_key(vk: u16, sc: u16, uc: u16, down: bool, cs: u16) -> Vec<u8> {
    format!("\x1b[{vk};{sc};{uc};{};{cs};1_", u8::from(down)).into_bytes()
}

/// Ctrl+C as a win32-input-mode key press and release (VK_C, scan 0x2E, char 0x03, LEFT_CTRL).
pub fn win32_ctrl_c() -> Vec<u8> {
    let mut v = win32_key(0x43, 0x2E, 3, true, 0x0008);
    v.extend(win32_key(0x43, 0x2E, 3, false, 0x0008));
    v
}

/// Ctrl+Break as a win32-input-mode key press and release (VK_CANCEL, scan 0x46, LEFT_CTRL, with
/// or without ENHANCED_KEY).
pub fn win32_ctrl_break(enhanced: bool) -> Vec<u8> {
    let cs = if enhanced { 0x0108 } else { 0x0008 };
    let mut v = win32_key(0x03, 0x46, 0, true, cs);
    v.extend(win32_key(0x03, 0x46, 0, false, cs));
    v
}

/// The interrupt and termination steps shared by the drivers. `signal` delivers a Unix signal
/// by number to the child (None on Windows).
pub fn run_steps(
    candidate: &str,
    writer: &SharedWriter,
    out: &mut Output,
    signal: Option<&dyn Fn(i32)>,
) {
    report(candidate, "spawn", out.wait_for("READY", Duration::from_secs(15)), "probe started");
    send(writer, b"hello\r");
    report(candidate, "echo", out.wait_for("GOT:hello", STEP), "typed line read back");

    let interrupt = if cfg!(windows) { "EVENT:CTRL_C" } else { "EVENT:SIGINT" };
    send(writer, b"\x03");
    report(candidate, "interrupt-byte-0x03", out.wait_for(interrupt, STEP), "byte 0x03 on the input");

    if cfg!(windows) {
        send(writer, &win32_ctrl_c());
        report(candidate, "interrupt-win32-input-mode", out.wait_for(interrupt, STEP), "Ctrl+C key sequence");
        for enhanced in [false, true] {
            send(writer, &win32_ctrl_break(enhanced));
            let step = if enhanced { "termination-win32-ctrl-break-enhanced" } else { "termination-win32-ctrl-break" };
            report(candidate, step, out.wait_for("EVENT:CTRL_BREAK", STEP), "Ctrl+Break key sequence");
        }
    }
    if let Some(signal) = signal {
        signal(2);
        report(candidate, "interrupt-kill-SIGINT", out.wait_for("EVENT:SIGINT", STEP), "kill(pid, SIGINT)");
        signal(15);
        report(candidate, "termination-kill-SIGTERM", out.wait_for("EVENT:SIGTERM", STEP), "kill(pid, SIGTERM)");
    }
    send(writer, b"after\r");
    report(candidate, "alive-after-events", out.wait_for("GOT:after", STEP), "probe still reads input");
}
