//! The open-file limit of `vix-mix` run as the program it is, started the way a desktop
//! session starts it: at a soft limit of 1024. While it runs, the kernel's own record of the
//! process shows the soft limit raised and the hard limit as it was given
//! ([#41](https://github.com/thechimaeraproject/vix-mix/issues/41)): a plugin built with JUCE
//! lowers a soft limit below 8192, hard limit and all, to 8192 as it loads.
//!
//! The run that is watched is `vix-mix ctl -`, which needs no display and no host and lives
//! until its standard input and its mixer have both closed; the raise comes first in `main`
//! whatever the run is for.
//! The other end of its socket is this test, which says the mixer's greeting and nothing
//! else. Linux only: the record read is `/proc/<pid>/limits`.

#![cfg(target_os = "linux")]

use std::io::Write;
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use vixmix_control::{GREETING, PROTOCOL};

/// What `limits.rs` asks for, written out: this test is what a change to it must pass.
const ASKED: u64 = 65_536;

/// The soft and hard open-file limits of the process `pid`, as the kernel tells them.
fn open_files(pid: &str) -> (u64, u64) {
    let limits = std::fs::read_to_string(format!("/proc/{pid}/limits")).expect("a live process");
    let line = limits
        .lines()
        .find(|line| line.starts_with("Max open files"))
        .unwrap_or_else(|| panic!("no open-file line in:\n{limits}"));
    let number = |word: &str| match word {
        "unlimited" => u64::MAX,
        word => word
            .parse()
            .unwrap_or_else(|_| panic!("`{word}` in `{line}`")),
    };
    let mut words = line["Max open files".len()..].split_whitespace();
    let soft = number(words.next().expect("a soft limit"));
    let hard = number(words.next().expect("a hard limit"));
    (soft, hard)
}

#[test]
fn started_at_the_sessions_1024_it_runs_with_a_raised_soft_limit_and_the_hard_limit_it_was_given() {
    // A short path: a socket's holds about a hundred bytes.
    let dir = std::env::temp_dir().join(format!("vmo{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    let socket: PathBuf = dir.join("c.sock");
    let listener = UnixListener::bind(&socket).expect("a socket to be the mixer on");
    listener.set_nonblocking(true).expect("a listener to poll");

    // The shell lowers the soft limit only, then becomes vix-mix: one process, one pid.
    let (_, given) = open_files("self");
    let mut child = Command::new("sh")
        .arg("-c")
        .arg(r#"ulimit -S -n 1024 && exec "$0" "$@""#)
        .arg(env!("CARGO_BIN_EXE_vix-mix"))
        .args(["ctl", "--socket"])
        .arg(&socket)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .expect("sh and vix-mix run");

    // Once it has connected and been greeted it is past the top of `main`, and it stays for
    // as long as its standard input is open.
    let waited = Instant::now();
    let mut mixer = loop {
        match listener.accept() {
            Ok((stream, _)) => break stream,
            Err(_) if waited.elapsed() < Duration::from_secs(20) => {
                assert_eq!(
                    child.try_wait().expect("the child is ours"),
                    None,
                    "vix-mix ctl ended before it connected"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("vix-mix ctl never connected: {error}"),
        }
    };
    writeln!(mixer, "{GREETING}{PROTOCOL}").expect("the greeting is sent");
    let running = open_files(&child.id().to_string());

    // The relay ends once its input has ended and the mixer has closed: both, here.
    drop(child.stdin.take());
    drop(mixer);
    let closing = Instant::now();
    let ended = loop {
        if let Some(ended) = child.try_wait().expect("the child is ours") {
            break ended;
        }
        if closing.elapsed() > Duration::from_secs(20) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("vix-mix ctl did not end when its input and its mixer did");
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(
        running,
        (given.min(ASKED), given),
        "soft and hard while vix-mix ran, started at 1024 and {given}"
    );
    assert!(
        ended.success(),
        "the relay ends well when its input does: {ended}"
    );
}
