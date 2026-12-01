//! Start at login (Linux; issue #35): the switch in Preferences writes or removes the
//! standard XDG autostart entry, `autostart/org.chimaeraproject.vixmix.desktop` under the
//! user's configuration directory (`XDG_CONFIG_HOME`, else `~/.config`). The file is named
//! for the app id, so Plasma's Autostart settings list it as Vix Mix and systemd runs it as
//! `app-org.chimaeraproject.vixmix@autostart.service`; started that way before the desktop has
//! a display, the mixer waits for it (`session.rs`).
//!
//! The switch's state is the file's, never kept in the setup: on when the entry is there and
//! not hidden (`Hidden=true`, or GNOME's `X-GNOME-Autostart-enabled=false`, which systemd
//! honours too), so an entry made in the desktop's own settings shows as on, and turning the
//! switch off removes it. What it writes starts the program that is running, by its absolute
//! path, as `packaging/linux/install.sh` writes `Exec` and `TryExec`, with the packaged
//! entry's name, comment, icon and window class (a test holds the two together).
//!
//! Under `--fake` there is no switch, only a note saying why: the entry would start the real
//! mixer at login. Elsewhere than Linux there is neither.

#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use std::path::{Path, PathBuf};

/// The entry's file name: the app id, which the desktop and systemd name it by.
pub const FILE: &str = "org.chimaeraproject.vixmix.desktop";
/// The packaged entry's `Name`.
pub const NAME: &str = "Vix Mix";
/// The packaged entry's `Comment`.
pub const COMMENT: &str =
    "Mix your microphones and apps through VST3 plugins into a Monitor and a Master mix";
/// The packaged entry's `Icon`: the app id.
pub const ICON: &str = "org.chimaeraproject.vixmix";
/// The packaged entry's `StartupWMClass`: the X11 class of the window.
pub const WM_CLASS: &str = "vix-mix";

/// What Preferences shows for starting at login.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Login {
    /// Nothing: no desktop here reads XDG autostart entries.
    #[default]
    Absent,
    /// A note in the switch's place, saying why there is none.
    Unavailable(String),
    /// The switch, over this entry.
    Entry(Autostart),
}

/// The autostart entry of one program in one configuration directory.
#[derive(Clone, Debug, PartialEq)]
pub struct Autostart {
    /// `<config>/autostart/org.chimaeraproject.vixmix.desktop`.
    pub file: PathBuf,
    /// The program it starts.
    pub program: PathBuf,
}

/// What this run of Vix Mix shows: the switch over the user's autostart directory and this
/// program, a note under `--fake` or when either cannot be named, nothing off Linux.
pub fn for_this_desktop(fake: bool) -> Login {
    #[cfg(target_os = "linux")]
    {
        if fake {
            return Login::Unavailable(
                "Start at login is not offered under --fake: the entry would start the real mixer at login."
                    .to_string(),
            );
        }
        let Some(config) = config_home(
            std::env::var_os("XDG_CONFIG_HOME"),
            std::env::var_os("HOME"),
        ) else {
            return Login::Unavailable(
                "Start at login needs a home folder: set HOME (or XDG_CONFIG_HOME) and start Vix Mix again."
                    .to_string(),
            );
        };
        match std::env::current_exe() {
            Ok(program) => Login::Entry(Autostart::in_config(&config, &running(program))),
            Err(e) => Login::Unavailable(format!(
                "Start at login cannot name this program ({e}): add Vix Mix in the desktop's Autostart settings instead."
            )),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = fake;
        Login::Absent
    }
}

/// The user's configuration directory: `XDG_CONFIG_HOME` when it is an absolute path (the
/// spec ignores a relative one), else `~/.config`.
fn config_home(
    xdg_config_home: Option<std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
) -> Option<PathBuf> {
    if let Some(dir) = xdg_config_home.map(PathBuf::from)
        && dir.is_absolute()
    {
        return Some(dir);
    }
    let home = PathBuf::from(home?);
    home.is_absolute().then(|| home.join(".config"))
}

/// The path of the program that is running. Linux names a program replaced while it runs (a
/// package upgrade) `<path> (deleted)`; the entry must start the new one at the same path.
fn running(program: PathBuf) -> PathBuf {
    match program.to_str().and_then(|p| p.strip_suffix(" (deleted)")) {
        Some(path) => PathBuf::from(path),
        None => program,
    }
}

impl Autostart {
    /// The entry of `program` under the configuration directory `config`.
    pub fn in_config(config: &Path, program: &Path) -> Autostart {
        Autostart {
            file: config.join("autostart").join(FILE),
            program: program.to_path_buf(),
        }
    }

    /// Whether the desktop starts Vix Mix at login: the entry is there and not hidden. An
    /// entry that cannot be read is off.
    pub fn is_on(&self) -> bool {
        let Ok(text) = std::fs::read_to_string(&self.file) else {
            return false;
        };
        let mut in_entry = false;
        let mut found = false;
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('[') {
                in_entry = line == "[Desktop Entry]";
                found |= in_entry;
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            if !in_entry {
                continue;
            }
            match (key.trim(), value.trim()) {
                ("Hidden", "true") | ("X-GNOME-Autostart-enabled", "false") => return false,
                _ => {}
            }
        }
        found
    }

    /// The entry this writes, or why it cannot name the program.
    pub fn entry(&self) -> Result<String, String> {
        let Some(program) = self.program.to_str() else {
            return Err(format!(
                "Start at login cannot be turned on: the path of this program, {}, is not UTF-8, which a desktop entry cannot hold. Install Vix Mix to a path that is",
                self.program.display()
            ));
        };
        // As install.sh: Exec double-quotes the path, inside which only these would still
        // need escaping; a control character no value may hold.
        if program
            .chars()
            .any(|c| c.is_control() || matches!(c, '"' | '`' | '$' | '\\' | '%'))
        {
            return Err(format!(
                "Start at login cannot be turned on: the path of this program, {program}, has a character a desktop entry cannot hold plainly (\", `, $, \\, % or a control character). Install Vix Mix to a path without one"
            ));
        }
        Ok(format!(
            "# Written by Vix Mix's Preferences (Start at login), which removes it again when the\n\
             # switch is turned off. The desktop's Autostart settings list it as Vix Mix.\n\
             [Desktop Entry]\n\
             Type=Application\n\
             Name={NAME}\n\
             Comment={COMMENT}\n\
             Exec=\"{program}\"\n\
             TryExec={program}\n\
             Icon={ICON}\n\
             Terminal=false\n\
             StartupWMClass={WM_CLASS}\n"
        ))
    }

    /// Turns starting at login on (writes the entry) or off (removes it); a failure says what
    /// failed and what to do.
    pub fn set(&self, on: bool) -> Result<(), String> {
        if on {
            self.write()
        } else {
            match std::fs::remove_file(&self.file) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(format!(
                    "Start at login could not be turned off: {} could not be removed ({e}). Remove it by hand, or turn Vix Mix off in the desktop's Autostart settings",
                    self.file.display()
                )),
            }
        }
    }

    /// Writes the entry whole: into a file beside it, then renamed over it.
    fn write(&self) -> Result<(), String> {
        let text = self.entry()?;
        let dir = self.file.parent().unwrap_or(Path::new("."));
        let failed = |e: std::io::Error| {
            format!(
                "Start at login could not be turned on: {} could not be written ({e}). Make sure that folder is yours and writable, or add Vix Mix in the desktop's Autostart settings",
                dir.display()
            )
        };
        std::fs::create_dir_all(dir).map_err(failed)?;
        let partial = dir.join(format!(".{FILE}.{}", std::process::id()));
        std::fs::write(&partial, text).map_err(failed)?;
        std::fs::rename(&partial, &self.file).map_err(|e| {
            let _ = std::fs::remove_file(&partial);
            failed(e)
        })
    }
}

// Unix paths and a Unix desktop: the switch is Linux's.
#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// A configuration directory of the test's own, empty.
    fn config(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("vix-mix-autostart-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn program() -> PathBuf {
        std::env::temp_dir().join("bin").join("vix-mix")
    }

    #[test]
    fn turning_it_on_writes_the_entry_and_off_removes_it() {
        let dir = config("toggle");
        let entry = Autostart::in_config(&dir, &program());
        assert_eq!(entry.file, dir.join("autostart").join(FILE));
        assert!(!entry.is_on(), "no entry: off");
        entry.set(true).unwrap();
        assert!(entry.is_on());
        let text = std::fs::read_to_string(&entry.file).unwrap();
        let path = program().to_str().unwrap().to_string();
        assert!(text.contains(&format!("\nExec=\"{path}\"\n")), "{text}");
        assert!(text.contains(&format!("\nTryExec={path}\n")), "{text}");
        // Nothing else left beside it.
        let names: Vec<_> = std::fs::read_dir(dir.join("autostart"))
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, [std::ffi::OsString::from(FILE)]);
        entry.set(false).unwrap();
        assert!(!entry.is_on());
        assert!(!entry.file.exists());
        entry.set(false).expect("off when already off");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_entry_the_desktop_made_shows_as_on_and_a_hidden_one_as_off() {
        let dir = config("desktop");
        let entry = Autostart::in_config(&dir, &program());
        std::fs::create_dir_all(dir.join("autostart")).unwrap();
        let made = "[Desktop Entry]\nType=Application\nName=Vix Mix\nExec=vix-mix\n";
        std::fs::write(&entry.file, made).unwrap();
        assert!(entry.is_on(), "Plasma's own copy of the packaged entry");
        for off in [
            "Hidden=true",
            "Hidden = true",
            "X-GNOME-Autostart-enabled=false",
        ] {
            std::fs::write(&entry.file, format!("{made}{off}\n")).unwrap();
            assert!(!entry.is_on(), "{off}");
        }
        // Hidden in another group does not hide the entry.
        std::fs::write(
            &entry.file,
            format!("{made}[Desktop Action x]\nHidden=true\n"),
        )
        .unwrap();
        assert!(entry.is_on());
        std::fs::write(&entry.file, "not an entry\n").unwrap();
        assert!(!entry.is_on());
        // Turning it off removes the desktop's copy too.
        std::fs::write(&entry.file, made).unwrap();
        entry.set(false).unwrap();
        assert!(!entry.file.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_that_cannot_be_written_says_what_failed_and_what_to_do() {
        let dir = config("blocked");
        // A file where the autostart folder would be.
        std::fs::write(dir.join("autostart"), "").unwrap();
        let entry = Autostart::in_config(&dir, &program());
        let problem = entry.set(true).expect_err("no folder to write in");
        assert!(problem.contains("could not be turned on"), "{problem}");
        assert!(problem.contains("Autostart settings"), "{problem}");
        assert!(!entry.is_on());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_path_an_entry_cannot_hold_is_refused_with_what_to_do() {
        for bad in [
            "/opt/50%/vix-mix",
            "/opt/$HOME/vix-mix",
            "/opt/a\"b/vix-mix",
            "/opt/a\nb",
        ] {
            let entry = Autostart::in_config(Path::new("/nowhere"), Path::new(bad));
            let problem = entry.entry().expect_err(bad);
            assert!(
                problem.contains("Install Vix Mix to a path without one"),
                "{problem}"
            );
        }
        // A space and the spec's other reserved characters are plain inside the quotes.
        let entry =
            Autostart::in_config(Path::new("/nowhere"), Path::new("/opt/my apps (x)/vix-mix"));
        assert!(
            entry
                .entry()
                .unwrap()
                .contains("Exec=\"/opt/my apps (x)/vix-mix\"")
        );
    }

    #[test]
    fn the_config_folder_is_xdg_config_home_else_dot_config() {
        let os = |s: &str| Some(std::ffi::OsString::from(s));
        assert_eq!(
            config_home(os("/home/a/cfg"), os("/home/a")),
            Some(PathBuf::from("/home/a/cfg"))
        );
        assert_eq!(
            config_home(os("relative"), os("/home/a")),
            Some(PathBuf::from("/home/a/.config")),
            "a relative XDG_CONFIG_HOME is ignored"
        );
        assert_eq!(
            config_home(None, os("/home/a")),
            Some(PathBuf::from("/home/a/.config"))
        );
        assert_eq!(config_home(None, None), None);
    }

    #[test]
    fn a_program_replaced_while_it_runs_is_started_at_its_path() {
        assert_eq!(
            running(PathBuf::from("/usr/bin/vix-mix (deleted)")),
            PathBuf::from("/usr/bin/vix-mix")
        );
        assert_eq!(
            running(PathBuf::from("/usr/bin/vix-mix")),
            PathBuf::from("/usr/bin/vix-mix")
        );
    }

    #[test]
    fn the_entry_names_vix_mix_as_the_packaged_entry_does_and_validates() {
        let packaged = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../packaging/linux")
            .join(FILE);
        let text = std::fs::read_to_string(&packaged).unwrap();
        let value = |text: &str, key: &str| {
            text.lines()
                .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
                .map(str::to_string)
        };
        let dir = config("validate");
        let entry = Autostart::in_config(&dir, &program());
        let written = entry.entry().unwrap();
        for key in [
            "Name",
            "Comment",
            "Icon",
            "StartupWMClass",
            "Type",
            "Terminal",
        ] {
            assert_eq!(value(&written, key), value(&text, key), "{key}");
        }
        assert_eq!(ICON, crate::desktop::APP_ID);
        assert_eq!(WM_CLASS, crate::desktop::WM_CLASS);
        assert_eq!(FILE, format!("{}.desktop", crate::desktop::APP_ID));
        // Valid by the desktop's own validator, where it is installed.
        entry.set(true).unwrap();
        match std::process::Command::new("desktop-file-validate")
            .arg(&entry.file)
            .output()
        {
            Ok(output) => assert!(
                output.status.success() && output.stdout.is_empty(),
                "desktop-file-validate: {}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ),
            Err(e) => {
                eprintln!("desktop-file-validate not run ({e}): the entry is checked by key only")
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
