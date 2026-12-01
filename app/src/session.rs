//! Waiting for the session's display (Linux; issue #35). Started at login by the desktop's
//! Autostart, Vix Mix runs as a unit of the user's systemd manager, and a login that follows a
//! logout within seconds can start that unit before the compositor has put `DISPLAY` and
//! `WAYLAND_DISPLAY` into the manager's environment. A process cannot gain a display in its
//! own environment after it starts, so this asks the manager for the session's environment
//! (`systemctl --user show-environment`) a few times a second until a display is there, then
//! takes it into this process before any thread exists ([`take`]).
//!
//! **When it waits** ([`should_wait`]): only when no display is in this process's environment
//! and systemd itself started this process as a unit: `INVOCATION_ID` is set and
//! `SYSTEMD_EXEC_PID` is this process's own pid. A child of anything else a unit started (a
//! terminal, a shell) inherits both, but the pid is its parent's, so a `vix-mix` typed into a
//! terminal, a text console or an SSH session fails at once as it always did, and never opens
//! a window on a desktop it was not started in.
//!
//! **For how long**: [`LIMIT`], polled every [`POLL`]. A display counts once its socket is
//! there (`$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY`, `/tmp/.X11-unix/X<n>`), so a manager that kept
//! the last session's names is not believed. A Wayland display with no X one yet is given
//! [`XWAYLAND_GRACE`] more for XWayland's, because plugin editors open only on X11; then it
//! goes on with Wayland alone. What it takes is [`TAKEN`]: the two displays and `XAUTHORITY`,
//! which children (a bridged plugin's editor) need too.
//!
//! Each read of the manager's environment and each socket is behind [`Session`], so the tests
//! drive the wait without a manager.

use std::path::{Path, PathBuf};
use std::time::Duration;

/// The variables any one of which gives winit a display.
pub const DISPLAYS: [&str; 3] = ["DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET"];

/// What is taken from the session's environment once its display is there.
pub const TAKEN: [&str; 3] = ["DISPLAY", "WAYLAND_DISPLAY", "XAUTHORITY"];

/// The longest it waits. A compositor is up within seconds of a login; a minute covers a slow
/// one (a first login's cold caches, a GPU driver loading) and still ends a wait that will
/// never be answered while the person is looking at the desktop, with a message.
pub const LIMIT: Duration = Duration::from_secs(60);

/// How often the session's environment is read while it waits.
pub const POLL: Duration = Duration::from_millis(250);

/// How long a Wayland display alone waits for XWayland's (`DISPLAY`) before going on.
pub const XWAYLAND_GRACE: Duration = Duration::from_secs(2);

/// Whether this process waits for a display.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// A display is in the environment: go on.
    HasDisplay,
    /// No display, and systemd started this process as a unit: wait for the session's.
    Wait,
    /// No display, and not started by systemd: go on and fail as before, at once.
    NoSession,
}

/// Whether to wait, from this process's environment (`var`) and pid.
pub fn should_wait(var: impl Fn(&str) -> Option<String>, pid: u32) -> Start {
    if DISPLAYS
        .iter()
        .any(|name| var(name).is_some_and(|v| !v.is_empty()))
    {
        return Start::HasDisplay;
    }
    let started_by_systemd = var("INVOCATION_ID").is_some_and(|v| !v.is_empty())
        && var("SYSTEMD_EXEC_PID").and_then(|v| v.trim().parse::<u32>().ok()) == Some(pid);
    if started_by_systemd {
        Start::Wait
    } else {
        Start::NoSession
    }
}

/// Why the session's environment could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unread {
    /// The manager cannot be asked at all (no `systemctl`): waiting would not help.
    Never(String),
    /// This read failed (the manager reloading, say); the next may not.
    Now(String),
}

/// Where the wait reads the session from.
pub trait Session {
    /// The manager's environment, as `systemctl --user show-environment` prints it.
    fn environment(&mut self) -> Result<String, Unread>;
    /// Whether a display's socket is there.
    fn exists(&self, path: &Path) -> bool;
    /// Waits `for_` before the next read.
    fn sleep(&mut self, for_: Duration);
}

/// The user's systemd manager, asked with `systemctl --user`.
pub struct Systemd;

impl Session for Systemd {
    fn environment(&mut self) -> Result<String, Unread> {
        let output = std::process::Command::new("systemctl")
            .args(["--user", "show-environment"])
            .stdin(std::process::Stdio::null())
            .output()
            .map_err(|e| Unread::Never(format!("`systemctl --user` could not be run: {e}")))?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            Err(Unread::Now(format!(
                "`systemctl --user show-environment` said {}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            )))
        }
    }
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }
    fn sleep(&mut self, for_: Duration) {
        std::thread::sleep(for_);
    }
}

/// Waits, bounded, for the session's display; answers what to take into this process
/// ([`TAKEN`], those the session has), or a message that says what failed and what to do.
/// Logs one line when it starts and one when it ends.
pub fn wait(
    session: &mut dyn Session,
    runtime_dir: Option<&Path>,
) -> Result<Vec<(String, String)>, String> {
    log::info!(
        "no display yet: systemd started Vix Mix before the desktop's compositor was up (a login right after a logout); waiting up to {} s for the session's display",
        LIMIT.as_secs()
    );
    let polls = (LIMIT.as_millis() / POLL.as_millis()) as u32;
    let grace = (XWAYLAND_GRACE.as_millis() / POLL.as_millis()) as u32;
    let mut wayland_alone = 0;
    let mut last_problem = None;
    for poll in 0..=polls {
        if poll > 0 {
            session.sleep(POLL);
        }
        let text = match session.environment() {
            Ok(text) => text,
            Err(Unread::Never(problem)) => {
                return Err(format!(
                    "no display, and the session's could not be waited for: {problem}. Start Vix Mix from the launcher once the desktop is up"
                ));
            }
            Err(Unread::Now(problem)) => {
                last_problem = Some(problem);
                continue;
            }
        };
        let env = parse_environment(&text);
        let get = |name: &str| {
            env.iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.as_str())
        };
        let x11 = get("DISPLAY").filter(|d| x11_up(session, d));
        let wayland = get("WAYLAND_DISPLAY").filter(|w| wayland_up(session, w, runtime_dir));
        let go = match (x11, wayland) {
            (Some(_), _) => true,
            (None, Some(_)) => {
                wayland_alone += 1;
                wayland_alone > grace
            }
            (None, None) => {
                wayland_alone = 0;
                false
            }
        };
        if go {
            let mut taken: Vec<(String, String)> = Vec::new();
            for name in TAKEN {
                let value = match name {
                    "DISPLAY" => x11,
                    "WAYLAND_DISPLAY" => wayland,
                    _ => get(name),
                };
                if let Some(value) = value {
                    taken.push((name.to_string(), value.to_string()));
                }
            }
            let waited = POLL * poll;
            log::info!(
                "the session's display is up after {:.1} s: going on with {}",
                waited.as_secs_f32(),
                taken
                    .iter()
                    .filter(|(name, _)| name != "XAUTHORITY")
                    .map(|(name, value)| format!("{name}={value}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            return Ok(taken);
        }
    }
    let why = match last_problem {
        Some(problem) => format!(" (the last read failed: {problem})"),
        None => String::new(),
    };
    Err(format!(
        "no display after waiting {} s for the session's: the user's systemd manager never had DISPLAY or WAYLAND_DISPLAY with its socket{why}. Start Vix Mix from the launcher once the desktop is up; `systemctl --user show-environment` lists DISPLAY when the desktop has exported it",
        LIMIT.as_secs()
    ))
}

/// Whether the X display `display` (`:0`, `:0.0`) has its socket. A display on another host
/// or in another form is believed as it is.
fn x11_up(session: &dyn Session, display: &str) -> bool {
    let Some(number) = display.strip_prefix(':') else {
        return !display.is_empty();
    };
    let number = number.split('.').next().unwrap_or_default();
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    session.exists(&Path::new("/tmp/.X11-unix").join(format!("X{number}")))
}

/// Whether the Wayland display `name` has its socket: an absolute path as it is, a name in
/// `runtime_dir`. Without a runtime directory a name is believed as it is.
fn wayland_up(session: &dyn Session, name: &str, runtime_dir: Option<&Path>) -> bool {
    if name.is_empty() {
        return false;
    }
    let path = PathBuf::from(name);
    if path.is_absolute() {
        return session.exists(&path);
    }
    match runtime_dir {
        Some(dir) => session.exists(&dir.join(name)),
        None => true,
    }
}

/// `systemctl show-environment`'s lines, `NAME=value` each, the value shell-quoted when it
/// needs it (`$'…'` with C escapes, or `'…'`, or `"…"`). A line that does not parse is left
/// out: only [`TAKEN`]'s are read, and theirs need no quoting in practice.
pub fn parse_environment(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let (name, raw) = line.split_once('=')?;
            if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                return None;
            }
            Some((name.to_string(), unquote(raw)?))
        })
        .collect()
}

/// One shell word: plain, `'…'`, `"…"` or `$'…'`.
fn unquote(raw: &str) -> Option<String> {
    if let Some(inner) = raw.strip_prefix("$'") {
        return c_unescape(inner.strip_suffix('\'')?);
    }
    if let Some(inner) = raw.strip_prefix('\'') {
        let inner = inner.strip_suffix('\'')?;
        return (!inner.contains('\'')).then(|| inner.to_string());
    }
    if let Some(inner) = raw.strip_prefix('"') {
        let inner = inner.strip_suffix('"')?;
        let mut out = String::new();
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                out.push(chars.next()?);
            } else {
                out.push(c);
            }
        }
        return Some(out);
    }
    Some(raw.to_string())
}

/// The inside of `$'…'`: `\\`, `\'`, `\"`, `\n` and the other C escapes, `\xNN`.
fn c_unescape(inner: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            let mut buffer = [0; 4];
            bytes.extend_from_slice(c.encode_utf8(&mut buffer).as_bytes());
            continue;
        }
        let byte = match chars.next()? {
            'a' => 0x07,
            'b' => 0x08,
            'e' => 0x1b,
            'f' => 0x0c,
            'n' => b'\n',
            'r' => b'\r',
            't' => b'\t',
            'v' => 0x0b,
            '\\' => b'\\',
            '\'' => b'\'',
            '"' => b'"',
            '?' => b'?',
            'x' => {
                let high = chars.next()?.to_digit(16)?;
                let low = chars.next()?.to_digit(16)?;
                (high * 16 + low) as u8
            }
            _ => return None,
        };
        bytes.push(byte);
    }
    String::from_utf8(bytes).ok()
}

/// Puts `taken` into this process's environment.
///
/// # Safety
///
/// No other thread may exist: another thread reading the environment through libc while it
/// changes is undefined behaviour, which is why the standard library marks `set_var` unsafe.
/// `main` calls it before the signal handling, the event loop or the host start a thread.
pub unsafe fn take(taken: &[(String, String)]) {
    for (name, value) in taken {
        // SAFETY: the caller promises this process has one thread.
        unsafe { std::env::set_var(name, value) };
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use super::*;

    /// A manager whose environment is read from a script, one entry a poll (the last
    /// repeated), with the sockets that exist.
    struct Scripted {
        reads: VecDeque<Result<String, Unread>>,
        last: Result<String, Unread>,
        sockets: Vec<PathBuf>,
        polls: u32,
        slept: Duration,
    }

    impl Scripted {
        fn new(reads: Vec<Result<&str, Unread>>, sockets: &[&str]) -> Scripted {
            let mut reads: VecDeque<_> = reads.into_iter().map(|r| r.map(str::to_string)).collect();
            let last = reads.pop_back().expect("a read");
            Scripted {
                reads,
                last,
                sockets: sockets.iter().map(PathBuf::from).collect(),
                polls: 0,
                slept: Duration::ZERO,
            }
        }
    }

    impl Session for Scripted {
        fn environment(&mut self) -> Result<String, Unread> {
            self.polls += 1;
            self.reads.pop_front().unwrap_or_else(|| self.last.clone())
        }
        fn exists(&self, path: &Path) -> bool {
            self.sockets.iter().any(|s| s == path)
        }
        fn sleep(&mut self, for_: Duration) {
            self.slept += for_;
        }
    }

    const RUN: &str = "/run/user/1000";
    const NONE: &str = "HOME=/home/someone\nXDG_RUNTIME_DIR=/run/user/1000\n";
    const UP: &str = "HOME=/home/someone\nDISPLAY=:0\nWAYLAND_DISPLAY=wayland-1\nXAUTHORITY=/run/user/1000/xauth_UpgIaX\n";
    const SOCKETS: [&str; 2] = ["/tmp/.X11-unix/X0", "/run/user/1000/wayland-1"];

    fn run(session: &mut Scripted) -> Result<Vec<(String, String)>, String> {
        wait(session, Some(Path::new(RUN)))
    }

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    #[test]
    fn a_display_that_appears_on_the_third_poll_is_taken_with_its_xauthority() {
        let mut session = Scripted::new(vec![Ok(NONE), Ok(NONE), Ok(UP)], &SOCKETS);
        let taken = run(&mut session).expect("the display came");
        assert_eq!(
            taken,
            pairs(&[
                ("DISPLAY", ":0"),
                ("WAYLAND_DISPLAY", "wayland-1"),
                ("XAUTHORITY", "/run/user/1000/xauth_UpgIaX"),
            ])
        );
        assert_eq!(session.polls, 3);
        assert_eq!(session.slept, POLL * 2, "polled a few times a second");
    }

    #[test]
    fn a_display_that_never_appears_ends_the_wait_at_its_bound_with_what_to_do() {
        let mut session = Scripted::new(vec![Ok(NONE)], &SOCKETS);
        let problem = run(&mut session).expect_err("no display came");
        assert!(session.slept >= LIMIT && session.slept < LIMIT + POLL);
        assert!(problem.contains("60 s"), "{problem}");
        assert!(
            problem.contains("Start Vix Mix from the launcher"),
            "{problem}"
        );
    }

    #[test]
    fn a_manager_that_cannot_be_asked_ends_the_wait_at_once() {
        let mut session = Scripted::new(
            vec![Err(Unread::Never("no systemctl".to_string()))],
            &SOCKETS,
        );
        let problem = run(&mut session).expect_err("nothing to ask");
        assert_eq!(session.polls, 1);
        assert!(problem.contains("no systemctl"), "{problem}");
        assert!(problem.contains("from the launcher"), "{problem}");
    }

    #[test]
    fn a_read_that_fails_is_tried_again_and_named_if_the_wait_runs_out() {
        let mut session = Scripted::new(
            vec![Err(Unread::Now("reloading".to_string())), Ok(UP)],
            &SOCKETS,
        );
        assert!(run(&mut session).is_ok());
        assert_eq!(session.polls, 2);
        let mut session = Scripted::new(vec![Err(Unread::Now("reloading".to_string()))], &SOCKETS);
        let problem = run(&mut session).expect_err("never read");
        assert!(problem.contains("reloading"), "{problem}");
    }

    #[test]
    fn a_display_whose_socket_is_gone_is_not_believed() {
        // The last session's names, left in a manager that outlived its logout.
        let mut session = Scripted::new(vec![Ok(UP)], &[]);
        assert!(run(&mut session).is_err());
        // Its socket made: believed.
        let mut session = Scripted::new(vec![Ok(UP)], &SOCKETS);
        assert!(run(&mut session).is_ok());
    }

    #[test]
    fn wayland_alone_waits_a_moment_for_xwayland_then_goes_on_without_it() {
        let wayland = "WAYLAND_DISPLAY=wayland-1\n";
        // XWayland's display follows a poll later: both are taken.
        let mut session = Scripted::new(vec![Ok(wayland), Ok(UP)], &SOCKETS);
        let taken = run(&mut session).unwrap();
        assert!(taken.iter().any(|(k, _)| k == "DISPLAY"));
        // It never comes: Wayland alone, after the grace.
        let mut session = Scripted::new(vec![Ok(wayland)], &SOCKETS);
        let taken = run(&mut session).unwrap();
        assert_eq!(taken, pairs(&[("WAYLAND_DISPLAY", "wayland-1")]));
        assert!(session.slept >= XWAYLAND_GRACE && session.slept <= XWAYLAND_GRACE + POLL);
    }

    #[test]
    fn quoted_values_are_read_as_systemctl_meant_them() {
        let text = "XAUTHORITY=$'/run/user/1000/xauth \\'a\\'\\x21'\nDISPLAY=':1'\nWAYLAND_DISPLAY=\"wayland-0\"\nLESSOPEN=$'||/usr/bin/lesspipe.sh %s'\nBROKEN=$'\\q'\nnot a line\n";
        let env = parse_environment(text);
        assert_eq!(
            env,
            pairs(&[
                ("XAUTHORITY", "/run/user/1000/xauth 'a'!"),
                ("DISPLAY", ":1"),
                ("WAYLAND_DISPLAY", "wayland-0"),
                ("LESSOPEN", "||/usr/bin/lesspipe.sh %s"),
            ])
        );
    }

    #[test]
    fn only_a_process_systemd_started_itself_waits() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |name: &str| {
                pairs
                    .iter()
                    .find(|(k, _)| *k == name)
                    .map(|(_, v)| (*v).to_string())
            }
        };
        // The autostart unit's own process.
        let unit = env(&[("INVOCATION_ID", "4f2a"), ("SYSTEMD_EXEC_PID", "4242")]);
        assert_eq!(should_wait(unit, 4242), Start::Wait);
        // Typed into a terminal a unit started: the pid is the terminal's.
        assert_eq!(should_wait(unit, 5000), Start::NoSession);
        // A text console or SSH: neither variable.
        assert_eq!(should_wait(env(&[]), 4242), Start::NoSession);
        assert_eq!(
            should_wait(env(&[("SYSTEMD_EXEC_PID", "4242")]), 4242),
            Start::NoSession
        );
        // A display already there: no wait, however it was started.
        let shown = env(&[
            ("INVOCATION_ID", "4f2a"),
            ("SYSTEMD_EXEC_PID", "4242"),
            ("WAYLAND_DISPLAY", "wayland-1"),
        ]);
        assert_eq!(should_wait(shown, 4242), Start::HasDisplay);
        assert_eq!(should_wait(env(&[("DISPLAY", ":0")]), 1), Start::HasDisplay);
        // An empty one is none.
        assert_eq!(
            should_wait(
                env(&[
                    ("DISPLAY", ""),
                    ("INVOCATION_ID", "x"),
                    ("SYSTEMD_EXEC_PID", "7")
                ]),
                7
            ),
            Start::Wait
        );
    }
}
