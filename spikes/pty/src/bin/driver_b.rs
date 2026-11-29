//! Candidate B: `nix::pty::openpty` on Unix (pty as the child's standard streams, no
//! controlling terminal without `unsafe`), `conpty` on Windows.

use pty_spike::{Output, SharedWriter, run_steps};

#[cfg(unix)]
fn main() {
    use std::fs::File;
    use std::process::{Command, Stdio};
    use std::sync::{Arc, Mutex};

    use nix::pty::openpty;
    use nix::sys::signal::{Signal, kill};
    use nix::unistd::Pid;
    use pty_spike::probe_path;

    let pty = openpty(None, None).expect("openpty");
    let slave = File::from(pty.slave);
    let mut child = Command::new(probe_path())
        .stdin(Stdio::from(slave.try_clone().expect("dup")))
        .stdout(Stdio::from(slave.try_clone().expect("dup")))
        .stderr(Stdio::from(slave))
        .spawn()
        .expect("spawn probe");
    let master = File::from(pty.master);
    let writer: SharedWriter = Arc::new(Mutex::new(Box::new(master.try_clone().expect("dup"))));
    let mut out = Output::spawn(Box::new(master), None);
    let pid = child.id() as i32;
    let signal = move |n: i32| {
        let sig = Signal::try_from(n).expect("signal");
        kill(Pid::from_raw(pid), sig).expect("kill");
    };
    run_steps("B-nix-openpty", &writer, &mut out, Some(&signal));
    let _ = child.kill();
    let _ = child.wait();
    println!("TRANSCRIPT B-nix-openpty\n{}\nEND TRANSCRIPT", out.transcript());
}

#[cfg(windows)]
fn main() {
    use std::sync::{Arc, Mutex};

    use pty_spike::probe_path;

    let probe = probe_path();
    let mut proc = conpty::spawn(probe.to_string_lossy().as_ref()).expect("conpty spawn");
    let writer: SharedWriter = Arc::new(Mutex::new(Box::new(proc.input().expect("input"))));
    let mut out = Output::spawn(Box::new(proc.output().expect("output")), Some(writer.clone()));
    run_steps("B-conpty", &writer, &mut out, None);
    let _ = proc.exit(0);
    println!("TRANSCRIPT B-conpty\n{}\nEND TRANSCRIPT", out.transcript());
}
