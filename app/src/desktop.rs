//! What the desktop knows a window of ours by: its name, which files it under Vix Mix's entry
//! in the task manager with its icon, and the activation token the launcher handed the
//! process, which ends the launch feedback and gives the new window the focus.
//!
//! **The name.** The desktop entry is `packaging/linux/org.chimaeraproject.vixmix.desktop`.
//! A Wayland window finds it by its app id, which must be the entry's file name ([`APP_ID`]);
//! an X11 window by its class, which the entry's `StartupWMClass` names ([`WM_CLASS`]). winit
//! sets no app id unless told, and takes the X11 class from the program's file name, so both
//! are said here rather than left to how the binary was installed.
//!
//! **The token.** A launcher hands it in the environment: `DESKTOP_STARTUP_ID` to an X11
//! window, `XDG_ACTIVATION_TOKEN` to a Wayland one. winit reads the one its event loop can
//! use, and the window made with it tells the desktop the launch is over. Both variables are
//! then removed, so no child process (the plugin scan's, a plugin's own) takes the token for
//! its own. Under a Wayland session an XWayland window (ours, whenever there is an X display)
//! is handed only the Wayland token, which it cannot use: there the desktop ends the feedback
//! itself, when the window of the entry's class appears.
//!
//! **Brought forward** ([`Forward`], issue 34): a second start of Vix Mix asks the running one
//! over its control socket (`raise`), and the window un-minimises, asks for the focus, and, if
//! it does not have it at once, asks for the user's attention, which it lets go of once it is
//! focused. This is all winit offers a window that exists: on X11 it un-minimises and asks for
//! the focus with `_NET_ACTIVE_WINDOW` from an application with no timestamp, which a window
//! manager that prevents focus stealing may refuse (KWin then marks the window as demanding
//! attention), and the attention is the urgency hint; on Wayland it can neither un-minimise
//! nor take the focus, and the attention is an activation token of its own, which a compositor
//! shows as the window demanding attention. winit uses a launcher's activation token only when
//! it makes a window, so the token a `raise` carries is not used here (it is logged): an X11
//! window would need `_NET_STARTUP_ID` set on it, and a Wayland one `xdg_activation_v1`'s
//! `activate`, neither of which winit exposes for a window that exists.
//!
//! Linux only, the names and the token; elsewhere each function hands back what it was given.

use winit::event_loop::ActiveEventLoop;
use winit::window::{ActivationToken, WindowAttributes};

/// The desktop entry's file name without `.desktop`, which is also the AppStream id and the
/// icon's name: the app id of a Wayland window.
#[cfg(any(target_os = "linux", test))]
pub const APP_ID: &str = "org.chimaeraproject.vixmix";

/// The class of an X11 window: the desktop entry's `StartupWMClass`.
#[cfg(any(target_os = "linux", test))]
pub const WM_CLASS: &str = "vix-mix";

/// The general and the instance name winit is given. On Wayland the general name is the app
/// id and the instance is unused; on X11 they are the class and the instance of `WM_CLASS`.
#[cfg(any(target_os = "linux", test))]
fn names(wayland: bool) -> (&'static str, &'static str) {
    if wayland {
        (APP_ID, WM_CLASS)
    } else {
        (WM_CLASS, WM_CLASS)
    }
}

/// `attributes` named for the desktop the event loop runs on: the console's window and every
/// editor's, so the task manager groups them under one entry.
pub fn named(attributes: WindowAttributes, event_loop: &ActiveEventLoop) -> WindowAttributes {
    #[cfg(target_os = "linux")]
    {
        // winit keeps one name for both; the X11 trait's `with_name` sets the same one.
        use winit::platform::wayland::{ActiveEventLoopExtWayland, WindowAttributesExtWayland};
        let (general, instance) = names(event_loop.is_wayland());
        attributes.with_name(general, instance)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = event_loop;
        attributes
    }
}

/// The launcher's activation token for this event loop, if it handed one, taken out of the
/// environment for good. Call it before anything starts a child process.
pub fn take_activation_token(event_loop: &ActiveEventLoop) -> Option<ActivationToken> {
    #[cfg(target_os = "linux")]
    {
        use winit::platform::startup_notify::{
            EventLoopExtStartupNotify, reset_activation_token_env,
        };
        let token = event_loop.read_token_from_env();
        reset_activation_token_env();
        token
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = event_loop;
        None
    }
}

/// `attributes` for the window the launch was for: made with `token`, it ends the launch
/// feedback and takes the focus.
pub fn launched(attributes: WindowAttributes, token: Option<ActivationToken>) -> WindowAttributes {
    #[cfg(target_os = "linux")]
    {
        use winit::platform::startup_notify::WindowAttributesExtStartupNotify;
        match token {
            Some(token) => attributes.with_activation_token(token),
            None => attributes,
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = token;
        attributes
    }
}

/// What bringing a window forward needs of it: winit's `Window`, or a fake in the tests.
pub trait Front {
    fn minimized(&self) -> bool;
    /// Un-minimise it.
    fn restore(&self);
    /// Ask for the focus.
    fn focus(&self);
    fn has_focus(&self) -> bool;
    /// Ask for the user's attention, or stop asking.
    fn attention(&self, on: bool);
}

impl Front for winit::window::Window {
    fn minimized(&self) -> bool {
        self.is_minimized() == Some(true)
    }
    fn restore(&self) {
        self.set_minimized(false);
    }
    fn focus(&self) {
        self.focus_window();
    }
    fn has_focus(&self) -> bool {
        winit::window::Window::has_focus(self)
    }
    fn attention(&self, on: bool) {
        self.request_user_attention(on.then_some(winit::window::UserAttentionType::Informational));
    }
}

/// Bringing the console's window forward when another start of Vix Mix asks (`raise`), and
/// letting go of the attention it asked for once it has the focus.
#[derive(Debug, Default)]
pub struct Forward {
    /// Attention was asked for and not yet let go of.
    asking: bool,
}

impl Forward {
    /// Un-minimises `window`, asks for the focus, and asks for attention unless it has the
    /// focus already. `token` is the activation token the request carried, which winit cannot
    /// use on a window that exists (the module says what it would take).
    pub fn raise(&mut self, window: &dyn Front, token: Option<&str>) {
        if let Some(token) = token {
            log::debug!(
                "asked to come forward with the activation token `{token}`, which winit can use only when it makes a window: asking for the focus without it"
            );
        }
        if window.minimized() {
            window.restore();
        }
        window.focus();
        if !window.has_focus() {
            window.attention(true);
            self.asking = true;
        }
    }

    /// The window's focus changed: once it has it, the attention asked for is let go of.
    pub fn focused(&mut self, window: &dyn Front, focused: bool) {
        if focused && self.asking {
            window.attention(false);
            self.asking = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::path::Path;

    use super::*;

    /// A window that records what it was asked, and is focused when the test says so.
    #[derive(Default)]
    struct Fake {
        minimized: Cell<bool>,
        focused: Cell<bool>,
        asked: RefCell<Vec<&'static str>>,
    }

    impl Front for Fake {
        fn minimized(&self) -> bool {
            self.minimized.get()
        }
        fn restore(&self) {
            self.minimized.set(false);
            self.asked.borrow_mut().push("restore");
        }
        fn focus(&self) {
            self.asked.borrow_mut().push("focus");
        }
        fn has_focus(&self) -> bool {
            self.focused.get()
        }
        fn attention(&self, on: bool) {
            self.asked
                .borrow_mut()
                .push(if on { "attention" } else { "attention off" });
        }
    }

    #[test]
    fn a_window_asked_forward_restores_asks_for_focus_and_for_attention_until_it_has_it() {
        let window = Fake::default();
        window.minimized.set(true);
        let mut forward = Forward::default();
        forward.raise(&window, Some("kwin-7f3a"));
        assert_eq!(*window.asked.borrow(), ["restore", "focus", "attention"]);
        assert!(!window.minimized());
        // Focused (the desktop granted it, or the user clicked): the attention goes, once.
        forward.focused(&window, true);
        forward.focused(&window, true);
        assert_eq!(window.asked.borrow().last(), Some(&"attention off"));
        assert_eq!(window.asked.borrow().len(), 4);

        // Already in front and focused: asked for the focus, and nothing more.
        let window = Fake::default();
        window.focused.set(true);
        forward.raise(&window, None);
        forward.focused(&window, true);
        assert_eq!(*window.asked.borrow(), ["focus"]);
    }

    #[test]
    fn the_desktop_entry_and_the_windows_name_each_other() {
        // The entry is found under the Wayland app id: its file name is the id.
        let entry = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../packaging/linux")
            .join(format!("{APP_ID}.desktop"));
        let text = std::fs::read_to_string(&entry).unwrap_or_else(|e| {
            panic!(
                "{}: {e}. A Wayland window finds its desktop entry by its app id, so the entry's file name and `APP_ID` move together",
                entry.display()
            )
        });
        let value = |key: &str| {
            text.lines()
                .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
        };
        assert_eq!(names(true).0, APP_ID, "a Wayland window's app id");
        // An X11 window is found by its class.
        assert_eq!(names(false), (WM_CLASS, WM_CLASS));
        assert_eq!(value("StartupWMClass"), Some(WM_CLASS));
        assert_eq!(value("Icon"), Some(APP_ID));
        // The window is made with the launcher's token, which is what `true` promises.
        assert_eq!(value("StartupNotify"), Some("true"));
    }
}
