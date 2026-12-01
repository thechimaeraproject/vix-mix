//! One mixer a session (issue 34): the lock the real host's process holds for its whole life,
//! and what a second start does when it finds it held.
//!
//! **The lock.** [`lock_path`]: `mixer.lock` in our directory of the session's runtime
//! directory (`$XDG_RUNTIME_DIR/vix-mix/mixer.lock`), whatever the configuration profile,
//! because two real mixers fight over PipeWire's node names and the desktop's apps whichever
//! setup each loads; with no runtime directory, and on Windows, in the profile's configuration
//! directory, since the setup file is then what two would share. [`claim_at`] takes it with
//! `File::try_lock` and keeps it in the [`Guard`]; the kernel lets it go when the process
//! ends, however it ends, so a mixer that crashed leaves nothing that stops the next.
//!
//! **What the holder writes in it.** Its process id when it takes it, and the path of its
//! control socket once that is open ([`Guard::announce`]): the running mixer may be under
//! another profile than the start that finds it, so the socket's path is read from here, not
//! worked out again.
//!
//! **A second start** finds the lock held, asks the running mixer over its socket to bring its
//! window forward (`raise`, with the launcher's activation token), says on standard error that
//! Vix Mix is already running and what it did, and exits 0 having started nothing: to a
//! launcher the start succeeded, and a restart policy does not loop on it. If the first
//! cannot be reached it still says so, with what to do, and still exits 0.
//!
//! Only the real host takes the lock: `--fake`, `--dump-png`, `--scan-bundle` and `ctl` never
//! do, and neither does `vixmix-host` (its tests boot hosts side by side).

use std::ffi::OsStr;
use std::fs::{self, File, TryLockError};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The lock file's name.
pub const LOCK_FILE: &str = "mixer.lock";

/// How long a second start waits for a running mixer that is still booting to open its
/// control socket.
pub const KNOCK_WAIT: Duration = Duration::from_secs(5);

/// How long a second start waits for the running mixer to answer `raise`.
#[cfg(unix)]
const ANSWER_WAIT: Duration = Duration::from_secs(5);

/// Where the lock is. `runtime_dir` is `XDG_RUNTIME_DIR` (a blank one is unset; Windows has
/// none) and `config_dir` the configuration profile's directory. `None` when there is
/// neither.
pub fn lock_path(runtime_dir: Option<&OsStr>, config_dir: Option<&Path>) -> Option<PathBuf> {
    #[cfg(unix)]
    if let Some(runtime) = runtime_dir.filter(|dir| !dir.is_empty()) {
        return Some(
            PathBuf::from(runtime)
                .join(vixmix_control::DIR_NAME)
                .join(LOCK_FILE),
        );
    }
    #[cfg(not(unix))]
    let _ = runtime_dir;
    config_dir.map(|dir| dir.join(LOCK_FILE))
}

/// The lock, held: dropping it (or the process ending) lets it go.
#[derive(Debug)]
pub struct Guard {
    file: File,
    path: PathBuf,
}

impl Guard {
    /// Where the lock is.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes the control socket's path into the lock file, beside the process id, for a
    /// second start to find the running mixer by.
    pub fn announce(&mut self, socket: &Path) {
        let said = said(Some(socket));
        if let Err(error) = rewrite(&mut self.file, &said) {
            log::warn!(
                "{} could not be written ({error}): a second start of Vix Mix will not find this one's control socket, and says to switch to this window from the task manager",
                self.path.display()
            );
        }
    }
}

/// What the holder writes: its process id, and its socket's path once there is one.
fn said(socket: Option<&Path>) -> String {
    let mut text = format!("pid {}\n", std::process::id());
    if let Some(socket) = socket {
        text.push_str(&format!("socket {}\n", socket.display()));
    }
    text
}

fn rewrite(file: &mut File, text: &str) -> io::Result<()> {
    file.set_len(0)?;
    file.seek(SeekFrom::Start(0))?;
    file.write_all(text.as_bytes())?;
    file.flush()
}

/// What a lock file says of its holder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Holder {
    pid: Option<u32>,
    socket: Option<PathBuf>,
}

impl Holder {
    /// Read from the file's text; a line not ended yet is not read.
    fn read(text: &str) -> Holder {
        let mut holder = Holder::default();
        for line in text.split_inclusive('\n') {
            let Some(line) = line.strip_suffix('\n') else {
                break;
            };
            if let Some(pid) = line.strip_prefix("pid ") {
                holder.pid = pid.trim().parse().ok();
            } else if let Some(socket) = line.strip_prefix("socket ") {
                holder.socket = Some(PathBuf::from(socket));
            }
        }
        holder
    }

    /// "Vix Mix is already running", with its process id when it is known.
    fn running(&self) -> String {
        match self.pid {
            Some(pid) => format!("Vix Mix is already running (process {pid})"),
            None => "Vix Mix is already running".to_string(),
        }
    }
}

/// What taking the lock came to.
#[derive(Debug)]
pub enum Claim {
    /// This process holds it: boot the real host.
    Held(Guard),
    /// Another mixer holds it. What was said on its behalf is here; this process starts
    /// nothing and exits 0.
    Running(String),
    /// It could not be taken or looked at (no directory for it, a file that cannot be made);
    /// why is here. The mixer runs without it, as it did before there was one.
    Unguarded(String),
}

/// Takes the lock at `path`, or, when another mixer holds it, asks that one to bring its
/// window forward with `token` and says what came of it. `wait` is how long a mixer still
/// booting is given to open its socket.
pub fn claim_at(path: &Path, token: Option<&str>, wait: Duration) -> Claim {
    if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        let mut made = fs::DirBuilder::new();
        made.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut made, 0o700);
        if let Err(error) = made.create(dir) {
            return Claim::Unguarded(unguarded(path, &error));
        }
    }
    let file = File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path);
    let mut file = match file {
        Ok(file) => file,
        Err(error) => return Claim::Unguarded(unguarded(path, &error)),
    };
    match file.try_lock() {
        Ok(()) => {
            // Ours: whatever it said was a mixer's that is gone.
            if let Err(error) = rewrite(&mut file, &said(None)) {
                log::warn!(
                    "{} is held, and its process id could not be written ({error}): a second start says only that Vix Mix is running",
                    path.display()
                );
            }
            Claim::Held(Guard {
                file,
                path: path.to_path_buf(),
            })
        }
        Err(TryLockError::WouldBlock) => Claim::Running(knock(path, token, wait)),
        Err(TryLockError::Error(error)) => Claim::Unguarded(unguarded(path, &error)),
    }
}

fn unguarded(path: &Path, error: &io::Error) -> String {
    format!(
        "{} could not be taken ({error}), so nothing stops a second Vix Mix from starting beside this one: check that its directory is yours to write",
        path.display()
    )
}

/// What a second start says, having asked the running mixer to come forward.
fn knock(path: &Path, token: Option<&str>, wait: Duration) -> String {
    let deadline = Instant::now() + wait;
    let holder = loop {
        let holder = read_holder(path);
        if holder.socket.is_some() || Instant::now() >= deadline {
            break holder;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let running = holder.running();
    let Some(socket) = holder.socket.clone() else {
        return format!(
            "{running} and has not opened its control socket, so its window could not be asked to come forward: it may still be starting (scanning plugins); switch to its window from the task manager once it opens. Nothing more was started"
        );
    };
    match ask_to_raise(&socket, token) {
        Ok(()) => format!(
            "{running}: asked its window to come forward, and started nothing more. Its control socket is {}",
            socket.display()
        ),
        Err(why) => format!(
            "{running}, and its window could not be asked to come forward ({why}): switch to it from the task manager, or quit it before starting Vix Mix again. Nothing more was started"
        ),
    }
}

/// What the lock file says now. Read, not locked: the holder's lock is advisory on Unix.
fn read_holder(path: &Path) -> Holder {
    let mut text = String::new();
    match File::open(path).and_then(|mut file| file.read_to_string(&mut text)) {
        Ok(_) => Holder::read(&text),
        // Windows locks the bytes as well; there is no socket to find there anyway.
        Err(_) => Holder::default(),
    }
}

/// `raise` over the running mixer's control socket.
#[cfg(unix)]
fn ask_to_raise(socket: &Path, token: Option<&str>) -> Result<(), String> {
    let mut session = vixmix_control::Session::connect(socket, Some(ANSWER_WAIT))
        .map_err(|error| error.to_string())?;
    let line = match token {
        Some(token) => format!("raise {token}"),
        None => "raise".to_string(),
    };
    let answer = session.ask(&line).map_err(|error| error.to_string())?;
    match answer.error {
        None => Ok(()),
        // An older Vix Mix, which has no `raise`.
        Some(refused) => Err(format!("it answered: {refused}")),
    }
}

#[cfg(not(unix))]
fn ask_to_raise(_socket: &Path, _token: Option<&str>) -> Result<(), String> {
    Err("this platform has no control socket to ask it over".to_string())
}

/// The activation token the launcher handed this process, to give the running mixer: the
/// X11 one (`DESKTOP_STARTUP_ID`) or the Wayland one (`XDG_ACTIVATION_TOKEN`), whichever is
/// set; one that is not a single word cannot be carried by a request and is left out.
pub fn launch_token(startup_id: Option<&OsStr>, activation: Option<&OsStr>) -> Option<String> {
    [startup_id, activation]
        .into_iter()
        .flatten()
        .filter_map(|value| value.to_str())
        .map(str::trim)
        .find(|value| !value.is_empty())
        .filter(|value| !value.contains(char::is_whitespace))
        .map(str::to_string)
}

/// The real host's guard, taken before anything else is: `None` for `--fake`, which never
/// takes it, and when it could not be taken (logged; the mixer runs as it did before there
/// was one). When another mixer holds it, this says so on standard error and ends the process
/// with 0.
pub fn claim_or_exit(fake: bool) -> Option<Guard> {
    if fake {
        return None;
    }
    let profile = vixmix_model::persist::profile(cfg!(debug_assertions));
    #[cfg(unix)]
    let runtime = std::env::var_os(vixmix_control::RUNTIME_ENV);
    #[cfg(not(unix))]
    let runtime: Option<std::ffi::OsString> = None;
    let Some(path) = lock_path(
        runtime.as_deref(),
        profile.as_ref().map(|profile| profile.dir.as_path()),
    ) else {
        log::warn!(
            "there is no runtime directory and no configuration directory to hold Vix Mix's lock in, so nothing stops a second Vix Mix from starting beside this one"
        );
        return None;
    };
    let token = launch_token(
        std::env::var_os("DESKTOP_STARTUP_ID").as_deref(),
        std::env::var_os("XDG_ACTIVATION_TOKEN").as_deref(),
    );
    match claim_at(&path, token.as_deref(), KNOCK_WAIT) {
        Claim::Held(guard) => Some(guard),
        Claim::Running(said) => {
            eprintln!("vix-mix: {said}");
            std::process::exit(0);
        }
        Claim::Unguarded(why) => {
            log::warn!("{why}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    static SCRATCH: AtomicU64 = AtomicU64::new(0);

    /// A directory of the test's own under the system's temporary directory, short enough
    /// for a socket beside the lock; removed when the test is done with it.
    struct Scratch(PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn scratch() -> Scratch {
        let dir = std::env::temp_dir().join(format!(
            "vg{}-{}",
            std::process::id(),
            SCRATCH.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a scratch directory");
        Scratch(dir)
    }

    #[test]
    fn the_lock_is_one_for_the_session_whatever_the_profile_or_the_profiles_without_one() {
        let config = Path::new("/home/u/.config/vix-mix/profiles/dev");
        #[cfg(unix)]
        {
            // Under the runtime directory: one name, the profile not in it.
            assert_eq!(
                lock_path(Some(OsStr::new("/run/user/1000")), Some(config)),
                Some(PathBuf::from("/run/user/1000/vix-mix/mixer.lock"))
            );
            assert_eq!(
                lock_path(Some(OsStr::new("/run/user/1000")), None),
                Some(PathBuf::from("/run/user/1000/vix-mix/mixer.lock"))
            );
        }
        // No runtime directory (or a blank one, or Windows): the profile's own directory.
        for runtime in [None, Some(OsStr::new(""))] {
            assert_eq!(
                lock_path(runtime, Some(config)),
                Some(config.join("mixer.lock"))
            );
        }
        assert_eq!(lock_path(None, None), None);
    }

    #[test]
    fn a_held_lock_says_who_holds_it_and_a_line_half_written_is_not_read() {
        assert_eq!(
            Holder::read("pid 41\nsocket /run/user/1000/vix-mix/control.sock\n"),
            Holder {
                pid: Some(41),
                socket: Some(PathBuf::from("/run/user/1000/vix-mix/control.sock")),
            }
        );
        assert_eq!(
            Holder::read("pid 41\nsocket /run/us"),
            Holder {
                pid: Some(41),
                socket: None,
            }
        );
        assert_eq!(Holder::read(""), Holder::default());
        assert_eq!(
            Holder::read("pid 41\n").running(),
            "Vix Mix is already running (process 41)"
        );
    }

    #[test]
    fn the_launchers_token_is_carried_when_it_is_one_word() {
        let os = |s: &'static str| Some(OsStr::new(s));
        assert_eq!(
            launch_token(os("kde-launch_TIME42"), None).as_deref(),
            Some("kde-launch_TIME42")
        );
        assert_eq!(
            launch_token(None, os("kwin-7f3a")).as_deref(),
            Some("kwin-7f3a")
        );
        assert_eq!(
            launch_token(os(""), os("kwin-7f3a")).as_deref(),
            Some("kwin-7f3a")
        );
        assert_eq!(launch_token(os("two words"), None), None);
        assert_eq!(launch_token(None, None), None);
    }

    #[test]
    fn a_second_claim_is_refused_while_the_guard_lives_and_let_in_once_it_is_dropped() {
        let scratch = scratch();
        let path = scratch.0.join(LOCK_FILE);
        let Claim::Held(guard) = claim_at(&path, None, Duration::ZERO) else {
            panic!("nothing holds it yet");
        };
        assert_eq!(guard.path(), path, "the guard says where its lock is");
        let Claim::Running(told) = claim_at(&path, None, Duration::ZERO) else {
            panic!("the guard holds it");
        };
        assert!(told.starts_with("Vix Mix is already running"), "{told}");
        drop(guard);
        // Let in once it is dropped: at once, but for a child process another test of this
        // program is starting at that instant, which between its fork and its exec holds a
        // copy of every file this process has open, the lock among them.
        let freed = Instant::now();
        loop {
            match claim_at(&path, None, Duration::ZERO) {
                Claim::Held(_) => break,
                _ if freed.elapsed() < Duration::from_secs(5) => {
                    std::thread::sleep(Duration::from_millis(2));
                }
                other => panic!("a dropped guard's lock is free for the next claim: {other:?}"),
            }
        }
    }

    // Unix: Windows locks the file's bytes as well, so only the holder could read them, and
    // there is no socket to announce there.
    #[cfg(unix)]
    #[test]
    fn the_holder_writes_its_process_and_then_its_socket() {
        let scratch = scratch();
        let path = scratch.0.join("run/vix-mix").join(LOCK_FILE);
        let Claim::Held(mut guard) = claim_at(&path, None, Duration::ZERO) else {
            panic!("nothing holds it yet");
        };
        assert_eq!(guard.path(), path);
        let pid = Some(std::process::id());
        assert_eq!(read_holder(&path), Holder { pid, socket: None });
        let socket = scratch.0.join("c.sock");
        guard.announce(&socket);
        assert_eq!(
            read_holder(&path),
            Holder {
                pid,
                socket: Some(socket)
            }
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(path.parent().unwrap())
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(
                mode & 0o777,
                0o700,
                "the directory it makes is the user's alone"
            );
        }
    }

    #[cfg(unix)]
    mod unix {
        use std::io::{BufRead, BufReader};
        use std::process::{Command, Stdio};
        use std::sync::atomic::AtomicBool;
        use std::sync::mpsc::sync_channel;
        use std::sync::{Arc, Mutex};

        use vixmix_control::{Listener, Raise, SERVE_BUDGET, Target, service};
        use vixmix_model::{Applied, Command as Cmd, Refused, Setup, apply, example};

        use super::*;

        /// Set for the child process of the test below, and only for it: where its lock is.
        const CHILD: &str = "VIXMIX_GUARD_TEST_LOCK";
        const HOLDS: &str = "guard::tests::unix::a_mixer_that_holds_the_lock_until_it_is_killed";

        /// The other side of `a_second_holder_is_refused_while_the_first_lives_and_let_in_once_it_is_gone`:
        /// a process that takes the lock, says so, and is killed without letting it go.
        #[test]
        #[ignore = "the child process of `a_second_holder_is_refused_while_the_first_lives_and_let_in_once_it_is_gone`"]
        fn a_mixer_that_holds_the_lock_until_it_is_killed() {
            let Some(path) = std::env::var_os(CHILD) else {
                return;
            };
            let Claim::Held(_guard) = claim_at(Path::new(&path), None, Duration::ZERO) else {
                panic!("the child takes the lock first");
            };
            println!("held");
            // Longer than the test waits, and not for ever if the test dies first.
            std::thread::sleep(Duration::from_secs(30));
        }

        #[test]
        fn a_second_holder_is_refused_while_the_first_lives_and_let_in_once_it_is_gone() {
            let scratch = scratch();
            let path = scratch.0.join(LOCK_FILE);
            let mut child = Command::new(std::env::current_exe().expect("this test program"))
                .args(["--ignored", "--exact", "--nocapture", HOLDS])
                .env(CHILD, &path)
                .stdout(Stdio::piped())
                .spawn()
                .expect("this test program runs again as the child");
            let mut said = BufReader::new(child.stdout.take().expect("piped")).lines();
            assert!(
                said.by_ref().map_while(Result::ok).any(|l| l == "held"),
                "the child ended without taking the lock"
            );

            // While it lives: refused, told who holds it, and nothing started.
            let Claim::Running(told) = claim_at(&path, None, Duration::ZERO) else {
                panic!("the child holds the lock");
            };
            assert!(
                told.contains(&format!(
                    "Vix Mix is already running (process {})",
                    child.id()
                )) && told.contains("switch to its window from the task manager"),
                "{told}"
            );

            // Killed, with no chance to clean up: the kernel lets the lock go, and the next
            // start takes it, though the file is still there.
            child.kill().expect("the child is ours");
            let _ = child.wait();
            assert!(path.exists(), "a killed holder leaves its file");
            let Claim::Held(_guard) = claim_at(&path, None, Duration::ZERO) else {
                panic!("a dead holder's lock is free");
            };
            assert_eq!(read_holder(&path).pid, Some(std::process::id()));
        }

        /// The model as a mixer, keeping each raise it was asked for, served on a thread as
        /// the window serves its host.
        struct Desk(Setup);

        impl Target for Desk {
            fn setup(&self) -> &Setup {
                &self.0
            }
            fn apply(&mut self, command: Cmd) -> Result<Applied, Refused> {
                apply(&mut self.0, command)
            }
        }

        #[test]
        fn a_second_start_asks_the_first_to_come_forward_and_starts_nothing() {
            let scratch = scratch();
            let lock = scratch.0.join(LOCK_FILE);
            let socket = scratch.0.join("c.sock");

            // The first mixer: the lock, then its socket, served on a thread.
            let Claim::Held(mut first) = claim_at(&lock, None, Duration::ZERO) else {
                panic!("nothing holds it yet");
            };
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
                            // Held across the serve: the answer leaves inside it, so whoever
                            // reads `raised` once answered finds what this serve kept.
                            let mut raised = raised.lock().unwrap();
                            let served = service.serve(SERVE_BUDGET, &mut desk);
                            assert!(!served.changed, "a raise changes nothing");
                            raised.extend(served.raise);
                        }
                    }
                })
            };
            let listener = Listener::open(&socket, connector).expect("the first listens");
            first.announce(&socket);

            // The second start: the request reaches the first with the launcher's token, and
            // what is said names the first and says nothing more was started.
            let Claim::Running(told) = claim_at(&lock, Some("kwin-7f3a"), KNOCK_WAIT) else {
                panic!("the first holds the lock");
            };
            assert!(
                told.starts_with(&format!(
                    "Vix Mix is already running (process {})",
                    std::process::id()
                )) && told.contains("asked its window to come forward, and started nothing more"),
                "{told}"
            );
            assert_eq!(
                *raised.lock().unwrap(),
                [Raise {
                    token: Some("kwin-7f3a".to_string())
                }]
            );

            // The first's socket gone (it is quitting): said, with what to do instead.
            drop(listener);
            let Claim::Running(told) = claim_at(&lock, None, Duration::ZERO) else {
                panic!("the first still holds the lock");
            };
            assert!(
                told.contains("could not be asked to come forward")
                    && told.contains("switch to it from the task manager")
                    && told.contains("Nothing more was started"),
                "{told}"
            );
            stop.store(true, Ordering::Release);
            serving.join().expect("the mixer's thread");
        }

        #[test]
        fn a_first_still_booting_is_waited_for_and_then_said_to_be_starting() {
            let scratch = scratch();
            let lock = scratch.0.join(LOCK_FILE);
            let Claim::Held(_first) = claim_at(&lock, None, Duration::ZERO) else {
                panic!("nothing holds it yet");
            };
            // No socket announced within the wait.
            let started = Instant::now();
            let Claim::Running(told) = claim_at(&lock, None, Duration::from_millis(200)) else {
                panic!("the first holds the lock");
            };
            assert!(started.elapsed() >= Duration::from_millis(200));
            assert!(
                told.contains("has not opened its control socket")
                    && told.contains("it may still be starting"),
                "{told}"
            );
        }
    }
}
