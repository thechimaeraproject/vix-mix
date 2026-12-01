//! The open-file limit Vix Mix runs with.
//!
//! A process has two limits on the files it may hold open (`RLIMIT_NOFILE`): a soft one,
//! which is the one enforced, and a hard one, the most the soft one may be raised to. A
//! process may lower its hard limit and can never raise it again, and everything it starts
//! inherits both.
//!
//! A desktop session starts a program at a soft limit of 1024. A plugin built with JUCE, as
//! its module is loaded into a process whose soft limit is below [`JUCE_FLOOR`], sets the soft
//! **and the hard** limit to that floor. Plugins load into this process, so one such plugin
//! cut Vix Mix to 8192 for the rest of its run, and with it every program Vix Mix started
//! afterwards: the hosts of its bridged Windows plugins, and through them a Wine prefix's
//! server, which ran out of files
//! ([#41](https://github.com/thechimaeraproject/vix-mix/issues/41)).
//!
//! [`raise_open_files`] raises the soft limit to [`OPEN_FILES`] before any plugin can load:
//! a JUCE plugin then finds it high enough and changes nothing, and the hard limit stays what
//! the session gave. It is not raised all the way to the hard limit, because what Vix Mix
//! starts inherits the soft one too: a program that walks every file number it could hold, or
//! sizes a table by it, pays for a limit in the millions, and some systems give a hard limit
//! near a thousand million.
//!
//! Unix only. Windows has no such limit to protect.

use std::io;

/// The soft limit Vix Mix asks for, or the hard limit where that is lower.
pub const OPEN_FILES: u64 = 65_536;

/// The soft limit below which a JUCE plugin, as its module loads, lowers both limits to this.
#[cfg(test)]
const JUCE_FLOOR: u64 = 8_192;

/// The soft limit to ask for, given the two the process has; `None` when it is high enough.
fn wanted(soft: u64, hard: u64) -> Option<u64> {
    let target = hard.min(OPEN_FILES);
    (soft < target).then_some(target)
}

/// What [`raise_open_files`] found and did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenFiles {
    /// The soft limit the process started with.
    pub was: u64,
    /// The soft limit it has now.
    pub now: u64,
    /// The hard limit, which is never changed.
    pub hard: u64,
}

/// Raises this process's soft open-file limit to [`OPEN_FILES`], or to its hard limit where
/// that is lower, and leaves a soft limit that is already there alone. The hard limit is
/// never touched. Call it before anything can load a plugin's module.
///
/// An error means the limit could not be read or raised, and is what it was.
pub fn raise_open_files() -> io::Result<OpenFiles> {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` is a valid `rlimit` for the call to fill.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // An unlimited hard limit is the type's largest value, which `wanted` caps like any other.
    // `rlim_t` is not the same integer on every Unix, so the casts are not always idle.
    #[allow(clippy::unnecessary_cast)]
    let (was, hard) = (limit.rlim_cur as u64, limit.rlim_max as u64);
    let Some(target) = wanted(was, hard) else {
        return Ok(OpenFiles {
            was,
            now: was,
            hard,
        });
    };
    // `target` is at most `OPEN_FILES`, which every `rlim_t` holds.
    #[allow(clippy::unnecessary_cast)]
    {
        limit.rlim_cur = target as libc::rlim_t;
    }
    // SAFETY: `limit` is a valid `rlimit`; raising a soft limit up to the hard one changes
    // only what this process may open from here on.
    if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(OpenFiles {
        was,
        now: target,
        hard,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_default_is_raised_and_the_hard_limit_is_the_ceiling() {
        // What a desktop session gives a program.
        assert_eq!(wanted(1_024, 1_048_576), Some(OPEN_FILES));
        // A hard limit below what we would ask for is all there is to take.
        assert_eq!(wanted(1_024, 4_096), Some(4_096));
        // An unlimited hard limit, and the thousand million some systems give.
        assert_eq!(wanted(1_024, u64::MAX), Some(OPEN_FILES));
        assert_eq!(wanted(1_024, 1_073_741_816), Some(OPEN_FILES));
    }

    #[test]
    fn a_limit_that_is_high_enough_is_left_alone() {
        assert_eq!(wanted(OPEN_FILES, 1_048_576), None);
        assert_eq!(wanted(1_048_576, 1_048_576), None);
        assert_eq!(wanted(4_096, 4_096), None);
    }

    #[test]
    fn wherever_the_hard_limit_allows_a_juce_plugin_finds_nothing_to_lower() {
        for soft in [256, 1_024, 4_096, JUCE_FLOOR - 1, JUCE_FLOOR, 20_000] {
            for hard in [JUCE_FLOOR, 65_536, 1_048_576, u64::MAX] {
                if soft > hard {
                    continue;
                }
                let after = wanted(soft, hard).unwrap_or(soft);
                assert!(
                    after >= JUCE_FLOOR && after <= hard && after >= soft,
                    "{soft}:{hard} became {after}"
                );
            }
        }
    }

    #[test]
    fn this_process_ends_with_the_limit_it_asked_for_and_its_hard_limit_untouched() {
        // Raising the soft limit only widens what the test program may open, so it can share
        // the process with the other tests; `app/tests/open_files.rs` starts the program
        // itself at the session's default.
        let first = raise_open_files().expect("the limit is ours to read and raise");
        assert_eq!(first.now, first.hard.min(OPEN_FILES).max(first.was));
        let again = raise_open_files().expect("and to read again");
        assert_eq!(
            again,
            OpenFiles {
                was: first.now,
                now: first.now,
                hard: first.hard
            },
            "a second call finds it raised and changes nothing"
        );
    }
}
