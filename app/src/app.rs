//! The winit application: the window, the host, the plugin editor windows, and one frame at
//! a time.
//!
//! **A frame.** The host's events (the backend's state, a toast, a removal and its Undo, a
//! rescan, an editor it closed), its meters into the window's
//! [`Meters`](crate::meters::Meters), the open editors served;
//! then egui runs [`ui::draw`], which returns what the gestures asked; the [`Shell`] carries
//! that out against the host; editors it queued open in windows of their own; the window
//! keeps at least the console's size. The pass is kept ([`Kept`]), and while nothing but the
//! meters changes the frames after it are of the meters alone: the faders painted again over
//! the kept tessellation, no egui pass ([`crate::meters_frame`]). Whatever else may have
//! changed drops what was kept ([`Running::changed`]).
//!
//! **Pacing** is the [`Pacer`]'s ([`crate::pacing`]): the event loop sleeps until the frame
//! or the hidden tick it names. Frames come only while the window can be seen: on a 60 Hz
//! grid while the meters move, when egui or a gesture wants one, at least every
//! [`EDITOR_POLL`](crate::editors::EDITOR_POLL) while an editor is open; never more than 60 a
//! second. Between frames the host is served when it asks ([`Host::next_poll`]), with a frame
//! only if it brought news. Minimised, zero-sized or fully covered, it draws nothing and
//! serves the host and the editors without a frame. With no backend, no editor, nothing to
//! animate and nothing the host waits for, it is idle.
//!
//! **From outside.** The control socket ([`crate::control`]) wakes the loop with
//! [`Asked::Control`] when a request waits; the requests are served against the host there
//! and then, with no frame. One that changed the setup asks for a frame, or, while the
//! window is hidden, for a poll of the host ([`Pacer::serve_soon`]): the poll is what tells
//! the socket's followers and makes the save due. Every poll goes through
//! [`control::poll`], so a change made in the window is told to them too.
//!
//! **Brought forward.** A control request `raise` (a second start of Vix Mix asking,
//! [`crate::guard`]) brings the window forward as winit allows ([`desktop::Forward`]); the
//! attention it asks for is let go of when the window is focused.
//!
//! **Closing.** The window's close button and a signal that asks ([`Asked::Close`]) both end
//! the event loop; `exiting` then closes every editor through the host, closes the control
//! socket, drops the host (its shutdown order) and then the window.
//!
//! **Viewport facts.** egui's facts about the window (where it is, its monitor, whether it is
//! minimised) are asked of the desktop when a window event may have changed them and at most
//! every [`VIEWPORT_CHECK`] otherwise, not every frame: on X11 each is a round trip.

use std::sync::Arc;
use std::time::Instant;

use vixmix_host::{AudioBackend, BootOptions, FakeHost, Host, RealHost};
use winit::application::ApplicationHandler;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy};
use winit::window::{Window, WindowId};

use crate::Startup;
use crate::control::{self, Control};
use crate::desktop;
use crate::editors::EditorWindows;
use crate::gpu::Gpu;
use crate::guard::Guard;
use crate::meters_frame::{Kept, Pass};
use crate::pacing::{Next, Pacer, VIEWPORT_CHECK, Wake, Wants};
use crate::shell::Shell;
use crate::theme::pop;
use crate::ui;

/// The event loop's own events: what something outside the window asks of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// Close, as the close button does. It names who asked: a signal (`crate::signals`, on
    /// Unix).
    // Only a signal sends it, and signals are taken on Unix alone: elsewhere the desktop
    // asks through the window, and nothing makes this.
    #[cfg_attr(not(unix), allow(dead_code))]
    Close(&'static str),
    /// A control request waits to be served ([`crate::control`]). Sent once however many
    /// wait.
    Control,
}

/// The winit application.
pub struct App {
    startup: Startup,
    /// How the control socket's threads wake the loop.
    proxy: EventLoopProxy<Asked>,
    /// The real host's lock, one mixer a session ([`crate::guard`]): held until the process
    /// ends, and told the control socket's path once it is open.
    guard: Option<Guard>,
    running: Option<Running>,
    failure: Option<String>,
}

impl App {
    pub fn new(startup: Startup, proxy: EventLoopProxy<Asked>, guard: Option<Guard>) -> App {
        App {
            startup,
            proxy,
            guard,
            running: None,
            failure: None,
        }
    }

    /// Why the window could not run, if it could not.
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }
}

/// Everything that exists while the window does.
struct Running {
    window: Arc<Window>,
    gpu: Gpu,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    host: Box<dyn Host>,
    /// The control socket and its clients; served against `host`, closed before it goes.
    control: Control,
    /// The window's state between frames: meters, gestures, the popover, the toasts.
    shell: Shell,
    /// The plugin editors' windows.
    editors: EditorWindows,
    /// Bringing the window forward when a second start asks.
    forward: desktop::Forward,
    /// When the window opened: the window's clock (egui's input time, the host's messages,
    /// the peak-hold lines) counts from it.
    opened: Instant,
    first_frame: bool,
    frames: u64,
    quit_after_frames: Option<u64>,
    /// When the next frame or hidden tick comes, and whether the window can be seen.
    pacer: Pacer,
    /// When egui's viewport facts were last asked of the desktop; `None` when an event may
    /// have changed them.
    viewport_checked: Option<Instant>,
    /// When the first frame reached the screen.
    first_drawn: Option<Instant>,
    /// The least size the window has been given, in points: what the content needs.
    min_size: egui::Vec2,
    /// The last egui pass, kept for the frames of the meters alone; `None` once anything but
    /// the meters may have changed.
    kept: Option<Kept>,
    /// Where a frame of the meters alone paints the faders again (`meters_frame::repaint`): a
    /// context of its own, so nothing it paints can reach the window's passes.
    scratch: egui::Context,
    /// How many egui passes the window has run.
    passes: u64,
    /// How many frames of the meters alone reached the screen.
    meters_alone_drawn: u64,
}

impl ApplicationHandler<Asked> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.running.is_some() {
            return;
        }
        match Running::new(event_loop, &self.startup, &self.proxy, self.guard.as_mut()) {
            Ok(running) => {
                running.window.request_redraw();
                self.running = Some(running);
            }
            Err(problem) => {
                self.failure = Some(problem);
                event_loop.exit();
            }
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, asked: Asked) {
        match asked {
            Asked::Close(by) => {
                // As the close button: the loop ends, and `exiting` closes in order.
                log::info!(
                    "{by} asked Vix Mix to close: closing as the window's close button does"
                );
                event_loop.exit();
            }
            Asked::Control => {
                if let Some(running) = &mut self.running {
                    running.heard(event_loop);
                }
            }
        }
    }

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        // The pacer's timer: a frame (meters, a quit count, editors, egui's `repaint_delay`),
        // or, while the window is hidden, the host and the editors served without one.
        let (StartCause::ResumeTimeReached { .. }, Some(running)) = (cause, &mut self.running)
        else {
            return;
        };
        let hidden = running.pacer.seen.hidden();
        match running.pacer.next() {
            // Hidden (or hidden since the frame was asked for): a tick without a frame.
            Next::Serve(_) | Next::Draw(_) if hidden => running.serve(event_loop),
            // In view, the host asked to be served before the next frame.
            Next::Serve(_) => running.poll_host(event_loop),
            Next::Draw(_) => running.redraw_soon(event_loop),
            Next::Wait => {}
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(running) = &mut self.running else {
            return;
        };
        if id != running.window.id() {
            // A plugin editor's window: closing it closes its editor through the host first;
            // a new size it took is told to its plugin.
            running
                .editors
                .window_event(running.host.as_mut(), id, &event);
            return;
        }
        // The redraw itself is not input: egui-winit answers it with `repaint: true`, and
        // honouring that would make every frame request the next one.
        if event == WindowEvent::RedrawRequested {
            if let Err(problem) = running.redraw(event_loop) {
                self.failure = Some(problem);
                event_loop.exit();
            }
            return;
        }
        let response = running.egui_state.on_window_event(&running.window, &event);
        if response.repaint {
            // egui took something from it: what the next pass draws may differ.
            running.changed();
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                running.gpu.resize(size.width, size.height);
                running.seen(|seen| seen.zero_size = size.width == 0 || size.height == 0);
            }
            WindowEvent::Occluded(occluded) => running.seen(|seen| seen.occluded = occluded),
            WindowEvent::Focused(focused) => {
                running.forward.focused(&*running.window, focused);
                running.seen(|_| {});
            }
            WindowEvent::Moved(_) | WindowEvent::ScaleFactorChanged { .. } => {
                running.seen(|_| {});
            }
            _ => {}
        }
        if response.repaint {
            running.wake(event_loop);
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // Every editor closes through the host before its window; the control socket
        // closes, so no request is taken for a host that is going; then the host goes (its
        // instances after their editors), then the window.
        if let Some(mut running) = self.running.take() {
            running.close_editors();
            let Running {
                host,
                window,
                control,
                ..
            } = running;
            drop(control);
            drop(host);
            drop(window);
        }
    }
}

impl Running {
    fn new(
        event_loop: &ActiveEventLoop,
        startup: &Startup,
        proxy: &EventLoopProxy<Asked>,
        guard: Option<&mut Guard>,
    ) -> Result<Running, String> {
        // Before the host boots: its plugin scan starts child processes, which would inherit
        // the launcher's token.
        let launch = desktop::take_activation_token(event_loop);
        let host: Box<dyn Host> = if startup.fake {
            Box::new(FakeHost::new())
        } else {
            Box::new(
                RealHost::boot(BootOptions {
                    config_dir: None,
                    debug_build: cfg!(debug_assertions),
                    audio: AudioBackend::APP,
                    plugin_dirs: None,
                    plugin_scan: crate::plugin_scan(),
                })
                .map_err(|e| e.to_string())?,
            )
        };
        // The control socket, once there is a host to serve its requests against. Its
        // threads wake the loop with our own event; a loop that has ended needs no wake.
        let wake = {
            let proxy = proxy.clone();
            move || {
                let _ = proxy.send_event(Asked::Control);
            }
        };
        let (control, no_socket) = Control::open(&control::profile_name(startup.fake), wake);
        // A second start finds this mixer's socket through its lock.
        if let (Some(guard), Some(socket)) = (guard, control.socket()) {
            guard.announce(socket);
        }
        let mut shell = Shell {
            login: crate::autostart::for_this_desktop(startup.fake),
            ..Shell::default()
        };
        if let Some(problem) = no_socket {
            // It says what to do; the window runs the same without the socket.
            log::warn!("{problem}");
            shell.toasts.show(problem, None, 0.0, pop::TOAST_HOST_S);
        }
        // The console's own size, as the prototype's window is; the first frame grows it to
        // fit a banner.
        let natural = ui::natural_size(host.setup());
        let least = ui::least_size(host.setup());
        let attributes = Window::default_attributes()
            .with_title("Vix Mix")
            .with_theme(Some(winit::window::Theme::Dark))
            .with_inner_size(winit::dpi::LogicalSize::new(natural.x, natural.y))
            .with_min_inner_size(winit::dpi::LogicalSize::new(least.x, least.y));
        // Named for the task manager, and made with the launcher's token: the launch is over.
        let attributes = desktop::launched(desktop::named(attributes, event_loop), launch);
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .map_err(|e| format!("no window: {e}"))?,
        );
        let gpu = Gpu::new(Arc::clone(&window), ui::clear_colour())?;

        let egui_ctx = egui::Context::default();
        ui::install(&egui_ctx);
        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            window.theme(),
            Some(gpu.max_texture_side()),
        );
        Ok(Running {
            window,
            gpu,
            egui_ctx,
            egui_state,
            host,
            control,
            shell,
            editors: EditorWindows::default(),
            forward: desktop::Forward::default(),
            opened: Instant::now(),
            first_frame: true,
            frames: 0,
            quit_after_frames: startup.quit_after_frames,
            pacer: Pacer::new(Instant::now()),
            viewport_checked: None,
            first_drawn: None,
            min_size: least,
            kept: None,
            scratch: egui::Context::default(),
            passes: 0,
            meters_alone_drawn: 0,
        })
    }

    /// Closes every open editor through the host. At exit it comes before the host goes.
    fn close_editors(&mut self) {
        self.editors.close_all(self.host.as_mut());
    }

    /// Whether the meters move or a `--quit-after-frames` count runs: frames on the grid.
    fn animating(&self) -> bool {
        self.shell.backend.live() || self.quit_after_frames.is_some()
    }

    /// A change to whether the window can be seen, from one of its events: the desktop is
    /// asked again whether it is minimised, egui's viewport facts are asked again at the next
    /// frame, and a window that has just come back into view draws.
    fn seen(&mut self, change: impl FnOnce(&mut crate::pacing::Visibility)) {
        self.changed();
        let was_hidden = self.pacer.seen.hidden();
        change(&mut self.pacer.seen);
        self.pacer.seen.minimized = self.window.is_minimized() == Some(true);
        self.viewport_checked = None;
        if was_hidden && !self.pacer.seen.hidden() {
            self.window.request_redraw();
        }
    }

    /// Asks the desktop again for egui's viewport facts when an event may have changed them
    /// or [`VIEWPORT_CHECK`] has passed; whether it is minimised comes with them.
    fn refresh_viewport(&mut self, now: Instant) {
        if self
            .viewport_checked
            .is_some_and(|at| now.saturating_duration_since(at) < VIEWPORT_CHECK)
        {
            return;
        }
        let info = self
            .egui_state
            .egui_input_mut()
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default();
        egui_winit::update_viewport_info(info, &self.egui_ctx, &self.window, self.first_frame);
        self.pacer.seen.minimized = info.minimized == Some(true);
        self.viewport_checked = Some(now);
    }

    /// A redraw the window was asked for: a frame, or, while it is hidden, a tick without one.
    fn redraw(&mut self, event_loop: &ActiveEventLoop) -> Result<(), String> {
        if self.pacer.seen.hidden() {
            // Asked to draw while hidden (an X11 expose as it comes back): the desktop's word.
            self.pacer.seen.minimized = self.window.is_minimized() == Some(true);
            if self.pacer.seen.hidden() {
                self.serve(event_loop);
                return Ok(());
            }
        }
        self.frame(event_loop)
    }

    /// The window's clock, in seconds: one clock for egui's input and the host's messages, so
    /// a message stamped as it arrives between frames shows for its whole time.
    fn clock(&self) -> f64 {
        self.opened.elapsed().as_secs_f64()
    }

    /// The host's events taken in, stamped with when they came, and the open editors served;
    /// whether the host had news.
    fn serve_host(&mut self) -> bool {
        let events = control::poll(self.host.as_mut(), &mut self.control);
        let news = !events.is_empty();
        if news {
            self.changed();
        }
        let now = self.clock();
        self.shell.events(events, now, &mut self.editors);
        self.editors.tick(self.host.as_mut());
        news
    }

    /// The control requests that wait, served against the host, with no frame. One that
    /// changed the setup shows on a frame, or, while the window is hidden, is polled out of
    /// the host as soon as the 60 Hz cap allows: the poll tells the socket's followers and
    /// makes the save due, and a hidden window with nothing else to do would never make it.
    fn heard(&mut self, event_loop: &ActiveEventLoop) {
        let served = self.control.serve(self.host.as_mut());
        if let Some(raise) = &served.raise {
            self.forward.raise(&*self.window, raise.token.as_deref());
        }
        // A request may have changed the setup: the next frame is a pass.
        self.changed();
        if !served.changed {
            return;
        }
        if self.pacer.seen.hidden() {
            schedule(event_loop, self.pacer.serve_soon(Instant::now()));
        } else {
            self.wake(event_loop);
        }
    }

    /// The hidden window's tick: the host and the editors served, nothing drawn. A window back
    /// in view with no event that said so (asked of the desktop each tick) draws instead.
    fn serve(&mut self, event_loop: &ActiveEventLoop) {
        let slot = self.pacer.begin(Instant::now());
        self.pacer.seen.minimized = self.window.is_minimized() == Some(true);
        if !self.pacer.seen.hidden() {
            self.redraw_soon(event_loop);
            return;
        }
        self.serve_hidden(event_loop, slot);
    }

    /// The host served between frames because it asked, the window in view: a frame only if
    /// it brought news, as soon as the 60 Hz cap allows.
    fn poll_host(&mut self, event_loop: &ActiveEventLoop) {
        let news = self.serve_host();
        if news && !self.editors.is_empty() {
            self.editors.follow(self.host.as_mut());
        }
        let now = Instant::now();
        match self.pacer.polled(now, self.host.next_poll(), news) {
            Next::Draw(at) if at <= now => self.redraw_soon(event_loop),
            next => schedule(event_loop, next),
        }
    }

    /// Asks for a frame; the loop waits for it, rather than waking again for a time already
    /// past, and the frame says when the next comes.
    fn redraw_soon(&self, event_loop: &ActiveEventLoop) {
        self.window.request_redraw();
        event_loop.set_control_flow(ControlFlow::Wait);
    }

    fn serve_hidden(&mut self, event_loop: &ActiveEventLoop, slot: Instant) {
        self.serve_host();
        if !self.editors.is_empty() {
            self.editors.follow(self.host.as_mut());
        }
        let wants = Wants {
            repaint: None,
            animating: self.animating(),
            editors: !self.editors.is_empty(),
            acted: false,
            poll: self.host.next_poll(),
        };
        let next = self.pacer.end(slot, Instant::now(), None, wants);
        schedule(event_loop, next);
    }

    fn frame(&mut self, event_loop: &ActiveEventLoop) -> Result<(), String> {
        let started = Instant::now();
        let slot = self.pacer.begin(started);
        self.refresh_viewport(started);
        if self.pacer.seen.hidden() {
            // The desktop says it is minimised: nothing to draw.
            self.serve_hidden(event_loop, slot);
            return Ok(());
        }
        self.serve_host();
        let now_ms = self.clock() * 1000.0;
        self.shell.meters.update(&self.host.meters(), now_ms);

        let mut raw_input = self.egui_state.take_egui_input(&self.window);
        // egui-winit's own clock starts with its state; the window's is the one the host's
        // messages were stamped with.
        raw_input.time = Some(self.clock());
        self.first_frame = false;
        let meters_alone = self
            .kept
            .as_ref()
            .is_some_and(|kept| kept.holds(&raw_input, self.host.stats()));
        let (drawn, repaint, acted) = if meters_alone {
            self.meters_alone()?
        } else {
            self.pass(event_loop, raw_input)?
        };
        // Only a frame that reached the screen counts; a refused one still takes its slot.
        if drawn {
            self.frames += 1;
            self.meters_alone_drawn += u64::from(meters_alone);
            self.first_drawn.get_or_insert(started);
        }
        if self.quit_after_frames.is_some_and(|n| self.frames >= n) {
            let took = self.first_drawn.map_or(0.0, |t| t.elapsed().as_secs_f64());
            log::info!(
                "drew {} frames in {took:.2} s after the first ({:.1} a second), {} of them of the meters alone; closing as --quit-after-frames asked",
                self.frames,
                (self.frames - 1) as f64 / took.max(f64::EPSILON),
                self.meters_alone_drawn,
            );
            event_loop.exit();
            return Ok(());
        }

        let wants = Wants {
            repaint,
            animating: self.animating(),
            editors: !self.editors.is_empty(),
            acted,
            poll: self.host.next_poll(),
        };
        let next = self.pacer.end(slot, Instant::now(), Some(drawn), wants);
        schedule(event_loop, next);
        Ok(())
    }

    /// egui's pass over the whole window, its gestures carried out, and the pass kept for the
    /// frames of the meters alone; whether it reached the screen, egui's repaint delay, and
    /// whether it acted.
    fn pass(
        &mut self,
        event_loop: &ActiveEventLoop,
        raw_input: egui::RawInput,
    ) -> Result<(bool, Option<std::time::Duration>, bool), String> {
        let input = raw_input.clone();
        let mut intents = Vec::new();
        let (shell, host) = (&mut self.shell, &*self.host);
        let output = self.egui_ctx.run_ui(raw_input, |root| {
            intents = ui::draw(root, shell, host);
        });
        self.passes += 1;
        let egui::FullOutput {
            platform_output,
            textures_delta,
            shapes,
            pixels_per_point,
            viewport_output,
        } = output;
        let repaint = viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|v| v.repaint_delay);
        // Kept before the gestures are carried out: it is what this pass drew.
        let mut kept = Kept::from_pass(
            &self.egui_ctx,
            &self.scratch,
            shapes,
            &Pass {
                input: &input,
                painted: &self.shell.painted,
                stats: self.shell.stats,
                repaint,
                pixels_per_point,
                passes: self.passes,
            },
            &self.shell.meters,
            self.host.setup(),
        );
        // A frame that acted draws again at once: what it changed shows on the next.
        let acted = !intents.is_empty();
        if acted {
            kept.forget();
        }
        if let Some(why) = kept.why_not() {
            log::trace!("the next frame is a pass too: {why}");
        }
        self.shell
            .dispatch(self.host.as_mut(), &mut self.editors, intents);
        self.shell
            .open_editors(event_loop, self.host.as_mut(), &mut self.editors);
        if !self.editors.is_empty() {
            self.editors.follow(self.host.as_mut());
        }
        self.fit();

        self.egui_state
            .handle_platform_output(&self.window, platform_output);
        let drawn = self
            .gpu
            .render(kept.primitives(), textures_delta, pixels_per_point)?;
        self.kept = Some(kept);
        Ok((drawn, repaint, acted))
    }

    /// A frame of the meters alone: the faders painted again over the kept pass, no egui
    /// pass. Whether it reached the screen; egui asked for no repaint, and nothing acted.
    fn meters_alone(&mut self) -> Result<(bool, Option<std::time::Duration>, bool), String> {
        let Some(kept) = self.kept.as_mut() else {
            return Ok((false, None, false));
        };
        kept.meters(&self.egui_ctx, &self.scratch, &self.shell.meters);
        if !self.editors.is_empty() {
            self.editors.follow(self.host.as_mut());
        }
        let drawn = self.gpu.render(
            kept.primitives(),
            egui::TexturesDelta::default(),
            kept.pixels_per_point(),
        )?;
        Ok((drawn, None, false))
    }

    /// Something besides the meters may have changed: the next frame is egui's pass.
    fn changed(&mut self) {
        self.kept = None;
    }

    /// Asks for a frame for input as soon as the 60 Hz cap allows, and none while hidden.
    fn wake(&mut self, event_loop: &ActiveEventLoop) {
        match self.pacer.wake(Instant::now()) {
            Wake::Now => self.redraw_soon(event_loop),
            // The frame, or a poll of the host that comes before it.
            Wake::At(_) => schedule(event_loop, self.pacer.next()),
            Wake::Nothing => {}
        }
    }

    /// Keeps the window at least as big as its content's least (the console at its least
    /// and the header's width, and the banner above it when there is one): its least size
    /// follows, and a window smaller than that grows to it. A bigger window the console
    /// fills.
    fn fit(&mut self) {
        let needed = self.shell.least;
        if needed.x <= 0.0 || needed == self.min_size {
            return;
        }
        self.min_size = needed;
        let size = winit::dpi::LogicalSize::new(needed.x, needed.y);
        self.window.set_min_inner_size(Some(size));
        let scale = self.window.scale_factor();
        let now: winit::dpi::LogicalSize<f32> = self.window.inner_size().to_logical(scale);
        if now.width < needed.x || now.height < needed.y {
            let _ = self.window.request_inner_size(winit::dpi::LogicalSize::new(
                now.width.max(needed.x),
                now.height.max(needed.y),
            ));
        }
    }
}

/// Sleeps the event loop until `next`, or until an event.
fn schedule(event_loop: &ActiveEventLoop, next: Next) {
    event_loop.set_control_flow(next.at().map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
}
