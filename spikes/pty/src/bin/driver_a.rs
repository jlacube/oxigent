//! Candidate A: `portable-pty` (pty with controlling terminal on Unix, ConPTY on Windows).

use std::sync::{Arc, Mutex};

use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use pty_spike::{Output, SharedWriter, probe_path, run_steps};

fn main() {
    let pty = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .expect("openpty");
    let mut child = pty
        .slave
        .spawn_command(CommandBuilder::new(probe_path()))
        .expect("spawn probe");
    drop(pty.slave);
    let writer: SharedWriter = Arc::new(Mutex::new(pty.master.take_writer().expect("writer")));
    let mut out = Output::spawn(pty.master.try_clone_reader().expect("reader"), Some(writer.clone()));

    #[cfg(unix)]
    let pid = child.process_id().expect("pid") as i32;
    #[cfg(unix)]
    let signal = move |n: i32| {
        use nix::sys::signal::{Signal, kill};
        use nix::unistd::Pid;
        let sig = Signal::try_from(n).expect("signal");
        kill(Pid::from_raw(pid), sig).expect("kill");
    };
    #[cfg(unix)]
    let signal_ref: Option<&dyn Fn(i32)> = Some(&signal);
    #[cfg(windows)]
    let signal_ref: Option<&dyn Fn(i32)> = None;

    run_steps("A-portable-pty", &writer, &mut out, signal_ref);
    let _ = child.kill();
    let _ = child.wait();
    println!("TRANSCRIPT A-portable-pty\n{}\nEND TRANSCRIPT", out.transcript());
}
