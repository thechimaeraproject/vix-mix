//! A second start of Vix Mix, run as the program it is, while this test holds the mixer's lock
//! in a runtime directory of its own and listens on the control socket the lock names: the
//! request reaches the mixer with the launcher's token, the start says so and exits 0, and
//! nothing else is started.
//!
//! The program runs with an emptied environment: a runtime and a configuration directory
//! under this test's scratch directory, no display and no PipeWire. If the lock were not
//! found held it would go on towards a window and stop there, at "no event loop", touching
//! neither the desktop nor its audio.

#![cfg(unix)]

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use vixmix_control::{Listener, Raise, SERVE_BUDGET, Target, service};
use vixmix_model::{Applied, Refused, Setup, apply, example};

static SCRATCH: AtomicU64 = AtomicU64::new(0);

struct Desk(Setup);

impl Target for Desk {
    fn setup(&self) -> &Setup {
        &self.0
    }
    fn apply(&mut self, command: vixmix_model::Command) -> Result<Applied, Refused> {
        apply(&mut self.0, command)
    }
}

/// A short directory of this test's own, removed when it is done.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn scratch() -> Scratch {
    let dir = std::env::temp_dir().join(format!(
        "vms{}-{}",
        std::process::id(),
        SCRATCH.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("run/vix-mix")).expect("a scratch directory");
    assert!(
        dir.as_os_str().len() < 70,
        "{} is too long for a socket under it: set TMPDIR to a shorter directory",
        dir.display()
    );
    Scratch(dir)
}

/// `vix-mix` with nothing asked, in an environment of this test's making alone.
fn start(scratch: &Path, token: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_vix-mix"));
    command
        .env_clear()
        .env("XDG_RUNTIME_DIR", scratch.join("run"))
        .env("XDG_CONFIG_HOME", scratch.join("config"))
        .env("CHIMAERA_CONFIG_DIR", scratch.join("config/vix-mix"));
    if let Some(token) = token {
        command.env("XDG_ACTIVATION_TOKEN", token);
    }
    command.output().expect("vix-mix runs")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn a_second_start_asks_the_running_mixer_forward_and_exits_0_having_started_nothing() {
    let scratch = scratch();
    let lock_path = scratch.0.join("run/vix-mix/mixer.lock");
    let socket = scratch.0.join("run/vix-mix/c.sock");

    // The running mixer: its socket, served on a thread, and its lock, which names the
    // socket as the mixer writes it.
    let (wake, woken) = sync_channel::<()>(1);
    let (mut service, connector) = service(move || {
        let _ = wake.try_send(());
    });
    let raised: Arc<Mutex<Vec<Raise>>> = Arc::default();
    let stop = Arc::new(AtomicBool::new(false));
    let serving = {
        let (raised, stop) = (Arc::clone(&raised), Arc::clone(&stop));
        std::thread::spawn(move || {
            let mut desk = Desk(example::setup());
            while !stop.load(Ordering::Acquire) {
                if woken.recv_timeout(Duration::from_millis(20)).is_ok() {
                    raised
                        .lock()
                        .unwrap()
                        .extend(service.serve(SERVE_BUDGET, &mut desk).raise);
                }
            }
        })
    };
    let listener = Listener::open(&socket, connector).expect("the mixer listens");
    let mut lock = File::options()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&lock_path)
        .expect("the lock file");
    lock.try_lock().expect("nothing else holds it");
    write!(lock, "pid 4242\nsocket {}\n", socket.display()).expect("written");

    let second = start(&scratch.0, Some("kwin-7f3a"));
    let said = stderr(&second);
    assert_eq!(second.status.code(), Some(0), "{said}");
    assert!(
        said.contains("vix-mix: Vix Mix is already running (process 4242): asked its window to come forward, and started nothing more"),
        "{said}"
    );
    assert!(
        !said.contains("no event loop"),
        "it stopped before any window: {said}"
    );
    assert_eq!(
        *raised.lock().unwrap(),
        [Raise {
            token: Some("kwin-7f3a".to_string())
        }],
        "the request reached the mixer with the launcher's token"
    );

    // The mixer quitting (its socket gone, the lock still held): still 0, still nothing
    // started, and what to do instead.
    drop(listener);
    let third = start(&scratch.0, None);
    let said = stderr(&third);
    assert_eq!(third.status.code(), Some(0), "{said}");
    assert!(
        said.contains("could not be asked to come forward")
            && said.contains("switch to it from the task manager"),
        "{said}"
    );
    assert!(!said.contains("no event loop"), "{said}");

    // The lock let go: the next start is the mixer, and goes on towards a window, which
    // this environment has none for.
    drop(lock);
    let first = start(&scratch.0, None);
    let said = stderr(&first);
    assert_eq!(first.status.code(), Some(1), "{said}");
    assert!(said.contains("no event loop"), "{said}");

    stop.store(true, Ordering::Release);
    serving.join().expect("the mixer's thread");
}
