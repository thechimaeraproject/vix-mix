# App (`vix-mix`)
**Owns:** `app/`

**Reference — the window as built by [handoff 05](../handoffs/05-app.md), shipped
2026-11-04.** `app/` is the `vix-mix` binary: prototype v5's console as a winit window with
egui drawn through egui-winit and egui-wgpu — Vix's shell
([`app/src/main.rs`](https://github.com/thechimaeraproject/Vix/blob/master/app/src/main.rs),
[`app/src/gpu.rs`](https://github.com/thechimaeraproject/Vix/blob/master/app/src/gpu.rs)), not
eframe, because each VST3 editor needs a winit window of its own and its raw handle. It drives
one `Host` (`RealHost`, or `FakeHost` with `--fake`) and owns nothing the host could: no
setup, no audio, no plugin. Every gesture becomes a `Command` the host applies; the window
draws the setup the host holds, every frame.

It depends on `vixmix-host` and `vixmix-model`; on `vixmix-control` for the control from
outside ([control.md](control.md); [The control socket](#the-control-socket)); on the kit's
`chimaeraproject-egui-audio` for
the meter fader, its scale, peak hold and the taper trait the meters read through
([kit-egui-audio.md](../kit-egui-audio.md)); on the kit's `chimaeraproject-vst3-host` only to
name the `EditorEvent` and `EditorSize` that `Host::tick_editors` and `Host::open_editor` hand
back; on `png` for the capture; on Unix, on `signal-hook` for the signals that ask it to
close. Its tests also take `vixmix-plugins`, because their
`Recorder` implements `Host`, whose `catalog` names `Catalog`, and to read the scan's
`ANSWER_MARK` and `SCAN_TIMEOUT`.

## The files

| File | What it is |
|---|---|
| `main.rs` | the command line, the real host's lock taken first (`guard`), the event loop (X11 on Linux), or the capture, or the plugin scan's child (`--scan-bundle`), or the control socket's command (`ctl`); how the real host scans (`plugin_scan`) |
| `guard.rs` | one mixer a session: the lock the real host's process holds (`claim_or_exit`, `claim_at`, `Guard`), where it is (`lock_path`), what it says of its holder, and a second start asking the first forward over its control socket |
| `app.rs` | the winit `ApplicationHandler`: the host and its polls, the window, the editor windows, one frame (or, hidden, one tick without a frame) at a time, egui's pass or a frame of the meters alone and what drops the kept pass (`Running::changed`), the loop's own events (`Asked`: close, or a control request waiting), what the window's events say of whether it can be seen, egui's viewport facts, the window's least size |
| `pacing.rs` | when the next frame comes (`Pacer`, `pacing::plan`): the 60 Hz grid, input under the same cap, a refused frame's slot, the hidden window's ticks, the host's own polls between frames, the poll after a change from outside (`serve_soon`) |
| `control.rs` | the control socket in the window (`Control`): which profile's socket is opened and where it listens (`Control::socket`, for the lock), the requests served against the host, a `raise` handed back to the window, the window's one poll of the host (`control::poll`), which tells the socket's followers |
| `ctl.rs` | `vix-mix ctl`: which mixer to ask, one request and its answer, `watch` until stopped, `-` as a relay of standard input and output, the exit codes |
| `shell.rs` | the window's state between frames (`Shell`), what it takes from the host's events (`Shell::events`) and what it does with a frame's `Intent`s: commands applied, refusals to the toast line, popovers opened and closed, Undo, stars and a rescan through the host, editors queued and then opened (`open_editors`) |
| `ui.rs` | what a frame draws and senses: the header and its display, the banner, the console, the open popover, the toast line |
| `console.rs` | the console row filling the window (`Geometry`): where each strip goes, the mixes pinned at the right, the channels' sideways scroll and what scrolls it (the wheel, the bar, a channel added, the focus, an insert dragged to an edge), the rects a popover hangs from and a drag lands in (what shows of them), the insert drag resolved after the last strip |
| `strip.rs` | a channel strip and a mix strip: rows (the well's and the faders' from the strip's height), header, the scale's marks and style (drawn by the kit), readouts, mute, link and ear, the add-channel column, the text helpers |
| `fader.rs` | a fader: which send or level a column is and the command each move sends, the jump to a press away from its line, the steps, the focus ring, and the kit's meter fader in the theme's sizes and colours, painted between the markers of the frame of the meters alone and recorded as painted (`Painted`), and painted again by the kit's painter (`fader::paint`) |
| `meters_frame.rs` | the frame of the meters alone: the last pass kept (`Kept`), tessellated a run at a time with each fader a run of its own, found between its markers and checked against a paint of it again; when a frame may be one of the meters alone (`Kept::holds`), and the faders painted again in their place (`Kept::meters`) |
| `well.rs` | the FX well: MON and MST, the slots with their square, gear and bin, the mark of a slot playing as a pass-through, the slot keys, "+ Add plugin", the scrolling list |
| `drag.rs` | an insert dragged within or between strips: where it lands, the drop line and outline, the ghost, the command a drop sends |
| `popover.rs` | the popovers: the source panel, the output panel, the add-channel menu, the menu and the preferences; where a popover goes |
| `browser.rs` | the plugin browser: the search, the nav and its counts, the list grouped A to Z, stars, the footer with a running plugin scan's progress, the bundles that failed; the list and the nav kept between frames, and only the rows in view drawn |
| `toast.rs` | the toast line, and the Undo command a toast carries |
| `editors.rs` | the plugin editor windows, made by an `Opener` and driven through `EditorWindow` (winit's in the app, a fake in the tests): open, resize, close through the host, titles |
| `desktop.rs` | what the desktop knows a window by: the Wayland app id and the X11 class that tie it to the desktop entry, and the launcher's activation token, read once and taken out of the environment; bringing the window forward when a second start asks (`Forward`, over the `Front` a window offers) |
| `session.rs` | Linux only: the wait for the session's display when systemd starts the mixer at login before the compositor has one, bounded, and the display taken into the process |
| `autostart.rs` | Preferences' Start at login: the XDG autostart entry written, read and removed, and what Preferences shows for it (`Login`) |
| `signals.rs` | Unix only: `SIGTERM`, `SIGINT` and `SIGHUP` taken as a request to close, and a second one ending a close that hangs |
| `limits.rs` | Unix only: the soft open-file limit raised at start, before a plugin's module can lower the hard one for good |
| `widgets.rs` | what every surface shares: hover, the focus ring, the text button, tick box and radio, headings, the text field, a popover's frame |
| `meters.rs` | the model's taper as the kit's `Taper`, a linear peak read on it, the console's bars (the kit's `PeakHold`) by channel and mix, the hold's timings |
| `icons.rs` | prototype v5's SVG icons, read once and followed with egui's painter, stroked or filled |
| `theme.rs` | the look as constants: colours, gradient, sizes (`size`, `pop`), fonts and their sizes |
| `gpu.rs` | the surface, the device the window and the capture both ask for (`device_descriptor`), and the one paint path: `upload` (egui's textures) and `encode` (a tessellated frame into a target); `Gpu::render` draws the primitives it is handed |
| `capture.rs` | `--dump-png`: one frame offscreen, read back, written as a PNG |
| `test_support.rs` | tests only: the headless `Harness` (and `Harness::quiet_frame`, a frame's input and egui's output, for the frame of the meters alone), the `Recorder` host (which can open editors and answer `tick_editors`), and `FakeWindows`, editor windows with no event loop |
| `acceptance.rs` | tests only: every gesture the handoff lists, with the command it sends |
| `assets/fonts/` | IBM Plex Sans Condensed (400, 500, 600) and IBM Plex Mono (400, 500), with `OFL.txt`, the SIL Open Font License they come under |

## The shell

`main.rs` parses the command line and runs the winit event loop; `app.rs` is the
`ApplicationHandler`. On `resumed` it boots the host, makes the window (titled "Vix Mix",
dark, at the console's natural size), the surface and the egui context. On `RedrawRequested`
it draws a frame, or, while the window is hidden, serves the host without one; the pacer's
timer wakes either ([Pacing](#pacing)). Events for an editor's window go to its editor
([Editor windows](#editor-windows)). On `CloseRequested` it exits, and so it does when a
signal asks (below); on `exiting` every editor closes
through the host (`Running::close_editors`, one call a shutdown order can place), then the
control socket closes, so no request is taken for a host that is going, then the
host goes (its instances after their editors), then the window. The loop has two events of
its own, `Asked::Close` (a signal, below) and `Asked::Control` (a request waiting on the
control socket, [The control socket](#the-control-socket)).
`gpu.rs` is the surface (a non-sRGB format, as egui-wgpu prefers; mailbox present where the
surface offers it, FIFO otherwise, because the window paces itself and FIFO's acquire stalled
for tens of milliseconds behind Windows' compositor) and the egui renderer, cleared to the window colour (`#131416`); a lost or outdated surface is reconfigured
and the frame skipped. Its `upload` and `encode` are shared with the capture, so the PNG is
drawn exactly as the window draws. Every GPU failure says what to do (update the driver, or
set `WGPU_BACKEND` to another backend).

The device asks wgpu for small memory blocks (`device_descriptor`, `MemoryHints::MemoryUsage`;
the capture's device is the same). wgpu takes GPU memory from the driver in blocks and hands
out pieces of them, and its default hint is sized for games: a 64 MiB block for memory the
CPU writes and a 128 MiB one for memory only the card touches. On an NVIDIA card without
Resizable BAR the first comes out of a 256 MiB window every program on the desktop shares
(BAR1) and stays mapped for as long as the mixer runs; when that window is full the driver
refuses the next mapping, the compositor's included
([#37](https://github.com/thechimaeraproject/vix-mix/issues/37)). With the hint the blocks
are 4 MiB and 8 MiB, the allocator adding more only when one fills, and a frame of the
console is a few hundred kilobytes. Measured on the RTX 3090 under Vulkan on 2026-11-13 with
`--fake`: the window's largest `/dev/nvidia0` mapping 64 MiB before and 4 MiB after, its
video memory 221 MiB before and 41 MiB after.

**The window's size.** It opens at the console's natural size (`ui::natural_size`: 900 × 488
for the example, 370 × 488 for a first start's one channel), and the console fills whatever
size it is given ([What a frame draws](#what-a-frame-draws)). Each frame reports the least it
can be (`Shell::least`): the console at its least (`console::least_size`: one channel in view
and both mixes whole, 342 wide, and the faders at their shortest, 364 tall) under the header
and the banner, and the header's own width so its display clears the title; the window's least
size follows, and a window smaller than that grows to it. A channel added does not widen the
window: the channels scroll, and the new one is scrolled into view.

**On Linux** the event loop runs on X11 whenever there is an X display (`DISPLAY`), so under
KDE's Wayland session the window is an XWayland one, because a VST3 editor embeds only in an
X11 window and the kit refuses Wayland handles. With no X display it runs on Wayland and logs
that editors cannot open. winit makes one event loop a process, so the choice is made before
trying. The later option, a separate X11 connection for editors only so the console can run
on Wayland, is the charter's open point.

**Waiting for the session's display** (Linux; `session.rs`; issue
[#35](https://github.com/thechimaeraproject/vix-mix/issues/35)). Started at login by the
desktop's Autostart, Vix Mix runs as a unit of the user's systemd manager
(`app-org.chimaeraproject.vixmix@autostart.service`), and a login right after a logout can
start it before KWin has put `DISPLAY` and `WAYLAND_DISPLAY` into the manager's environment:
it found neither and exited 1, and the unit is not restarted. A process cannot gain a display
after it starts, so `main`, after the command line and the uses that need no display (`ctl`,
`--scan-bundle`, `--dump-png`) and before the event loop is made, waits for one when it has
none and systemd itself started it (`session::should_wait`: `INVOCATION_ID` is set and
`SYSTEMD_EXEC_PID` is this process's pid; a child of a unit's process, such as a shell in a
terminal, inherits both with its parent's pid). Anything else (a `vix-mix` typed in a text
console, over SSH, or in a terminal) fails at once as before and opens no window on a desktop
it was not started in. The wait reads `systemctl --user show-environment` every 250 ms for at
most 60 s, believing a display only once its socket is there (`$XDG_RUNTIME_DIR/<name>`,
`/tmp/.X11-unix/X<n>`), so names a manager kept from the last session do not count; a Wayland
display alone waits 2 s more for XWayland's, since plugin editors open only on X11, then goes
on without it. It logs one line when it starts and one when it ends. Then `DISPLAY`,
`WAYLAND_DISPLAY` and `XAUTHORITY` as the session has them are set in this process with
`std::env::set_var`, which is sound there because no thread exists yet (the signal handling,
the event loop and the host make the first), and every child (the plugin scan's, a bridged
plugin's editor) inherits them. A manager that cannot be asked (no `systemctl`) ends the wait
at once; a read that fails is tried again. When the 60 s run out it exits 1 with a message
that says to start Vix Mix from the launcher once the desktop is up. A minute covers a slow
compositor (a first login's cold caches, a GPU driver loading) and still ends a wait that will
never be answered while the person is at the desktop.

**Start at login** (Linux; `autostart.rs`; issue #35). Preferences has a switch that writes or
removes the standard XDG autostart entry, `autostart/org.chimaeraproject.vixmix.desktop` under
the user's configuration directory (`XDG_CONFIG_HOME` when it is absolute, else `~/.config`).
The file is named for the app id, so Plasma's Autostart settings list the same entry as Vix
Mix and systemd runs it as the unit above. The switch's state is the file's and nothing is
kept in the setup: it is on when the entry is there and not hidden (`Hidden=true`, or GNOME's
`X-GNOME-Autostart-enabled=false`, which systemd honours too), read when Preferences opens and
after each press, so an entry made in the desktop's own settings shows as on, and turning the
switch off removes it. The entry starts the program that is running by its absolute path,
double-quoted in `Exec` and plain in `TryExec` as `packaging/linux/install.sh` writes them
(a path with `"`, `` ` ``, `$`, `\`, `%` or a control character is refused with what to do; a
program replaced while it runs, which Linux names `<path> (deleted)`, is named by its path),
with the packaged entry's `Name`, `Comment`, `Icon` and `StartupWMClass`; it is written whole
(a file beside it, renamed over it). A failure is a toast that says what failed and what to do.
Under `--fake` there is no switch: a note in its place says the entry would start the real
mixer at login. Elsewhere than Linux there is neither. A user service with `Restart=` was
considered and not taken: the desktop's own Autostart, which the person can see and change,
starts the mixer, and the wait covers the login that came too soon.

**A signal that asks to close** (Unix; `signals.rs`; issue
[#12](https://github.com/thechimaeraproject/vix-mix/issues/12)). `SIGTERM` (a `pkill vix-mix`,
a logout, systemd stopping the session), `SIGINT` (Ctrl+C in the terminal that started it) and
`SIGHUP` (that terminal closed) each end a process where it stands, which skipped the host's
shutdown: the apps it routed stayed on sinks that were gone, and a change younger than the
autosave was lost. `main` takes the three before the loop runs. A thread of their own
(`vix-mix-signals`) sends the loop `Asked::Close` with the signal's
name; the window logs who asked and exits as it does on `CloseRequested`, so `exiting` runs
the same order and the process ends with 0. A signal that arrives while the host boots is
served once it has. A second signal, while the close has not ended the process, does what the
signal always did, so a close that hangs can still be stopped without `kill -9`. `SIGKILL`
cannot be taken and still leaves everything where it stood. If the signals cannot be taken, a
warning says so and what to do instead (close the window).

**The open-file limit** (Unix; `limits.rs`; issue
[#41](https://github.com/thechimaeraproject/vix-mix/issues/41)). A process has a soft limit
on its open files, the one enforced, and a hard one, the most the soft one may be raised to;
a hard limit once lowered cannot be raised again, and every program the process starts
inherits both. A desktop session starts a program at a soft limit of 1024. A plugin built
with JUCE, as its module loads into a process whose soft limit is below 8192, sets both
limits to 8192, and plugins load into this process: one such plugin cut Vix Mix to 8192 for
the rest of its run, and with it the hosts of its bridged Windows plugins and the Wine
server they started, which ran out of files. So `main` raises the soft limit first of all,
whatever the run is for (`limits::raise_open_files`): to 65536, or to the hard limit where
that is lower, and a soft limit already there is left alone. A JUCE plugin then finds it
high enough and changes nothing, and the hard limit is never touched, so what Vix Mix starts
has the hard limit the session gave. It is not raised to the hard limit itself, because
what Vix Mix starts inherits the soft one too: a program that walks every file number it
could hold, or sizes a table by it, pays for a limit in the millions, and some systems give
a hard limit near a thousand million. The plugin scan's children (`--scan-bundle`) inherit
the raised limit. A limit that cannot be raised is a warning that says what a JUCE plugin
will then do and how to start Vix Mix with a higher one.

**What the desktop knows a window by** (Linux; `desktop.rs`; issue
[#18](https://github.com/thechimaeraproject/vix-mix/issues/18)). The console's window and
every editor's are named for the desktop entry
(`packaging/linux/org.chimaeraproject.vixmix.desktop`), so the task manager files them under
it with its icon: on Wayland their app id is the entry's file name,
`org.chimaeraproject.vixmix`; on X11 their class is `vix-mix`, the entry's `StartupWMClass`
(left alone, winit sets no app id and takes the class from the program's file name). The
launcher's activation token is read at `resumed`, before the host boots, because its plugin
scan starts child processes: `DESKTOP_STARTUP_ID` when the loop runs on X11,
`XDG_ACTIVATION_TOKEN` on Wayland, and both are then removed from the environment so no child
takes the token for its own. The console's window is made with it, which ends the launch
feedback and gives the window the focus; that is what the entry's `StartupNotify=true`
promises. Plasma's Wayland session hands an app only `XDG_ACTIVATION_TOKEN` (read from a
running Vix Mix on 2026-11-11), which an XWayland window cannot use: there KWin ends the
feedback itself when a window of the launched entry is activated, and it finds ours through
`StartupWMClass`.

**One mixer a session** (`guard.rs`; issue
[#34](https://github.com/thechimaeraproject/vix-mix/issues/34)). Two real mixers boot from the
same setup, connect to PipeWire under the same name with the same node names, each route every
app it finds into its own sinks and each save the setup on its own debounce; on 2026-11-10 one
started by Plasma's Autostart and one from the launcher ran side by side for two hours. So
before anything else, for the real host only (not `--fake`, `--dump-png`, `--scan-bundle` or
`ctl`), `main` takes a lock (`guard::claim_or_exit`), before the event loop, a window, a
PipeWire connection or a plugin scan exists, and the `App` keeps it until the process ends;
the kernel lets it go however the process ends, so a mixer that crashed stops nothing.

- **Where.** `$XDG_RUNTIME_DIR/vix-mix/mixer.lock` (`guard::lock_path`), one for the session
  whatever the configuration profile: two real mixers fight over PipeWire and the desktop's
  apps whichever setup each loads, so a debug build's real host is refused while the
  installed mixer runs too (`--fake` is not). With no runtime directory, and on Windows, it
  is `mixer.lock` in the profile's configuration directory, since the setup file is then what
  two would share. The directory is made the user's alone (0700) when it is missing.
- **What it says.** The holder writes its process id when it takes it, and the path of its
  control socket once that is open (`Guard::announce`, called by `resumed` after
  `Control::open`): the running mixer may be under another profile than the start that finds
  it, or have its socket where `VIXMIX_CONTROL_SOCKET` put it, so a second start reads the path
  from the lock and does not work it out again.
- **A second start** finds the lock held and starts nothing: no event loop, no window, no host.
  It reads the socket's path from the lock (waiting up to `KNOCK_WAIT`, 5 s, for a mixer still
  booting to open it), sends `raise` with the activation token its launcher handed it
  (`DESKTOP_STARTUP_ID`, else `XDG_ACTIVATION_TOKEN`; one that is not a single word is left
  out), says on standard error `vix-mix: Vix Mix is already running (process N): asked its
  window to come forward, and started nothing more`, and exits 0: to a launcher the start
  succeeded, and a restart policy does not loop on it. When the running mixer cannot be
  reached (still booting past the wait, its socket not open, an older Vix Mix with no
  `raise`) it says so with what to do (switch to its window from the task manager, or quit it
  first) and still exits 0 having started nothing.
- **When the lock cannot be taken** (no directory for it, a file that cannot be made) the
  mixer runs as it did before there was one, and the log says that nothing stops a second.

**Brought forward** (`desktop::Forward`). The window serves `raise` as any request
([The control socket](#the-control-socket)): it un-minimises the window, asks for the focus,
and, unless it has it at once, asks for the user's attention, which it lets go of when the
window is focused. That is everything winit offers a window that exists, and what it does
depends on where the window runs:

- **X11** (and XWayland, our window whenever `DISPLAY` is set): un-minimising and the focus
  are both `_NET_ACTIVE_WINDOW` from an application with no timestamp. KWin then compares the
  window's last user time with the active window's and, when the request loses, marks the
  window as demanding attention instead of activating it; the attention winit asks for is
  the urgency hint. A window that is already active stays so.
- **Wayland** (no X display): winit can neither un-minimise nor take the focus; the attention
  is an `xdg_activation_v1` token of the window's own, which a compositor shows as the window
  demanding attention.
- **The token** a `raise` carries is not used: winit applies a launcher's token only to a
  window it is making (`with_activation_token`), and offers no way to hand one to a window
  that exists. An X11 window would need `_NET_STARTUP_ID` set to it (KWin activates a window
  whose startup id carries a fresh `_TIME` stamp) and a Wayland one `xdg_activation_v1`'s
  `activate` with it on its surface. It is logged at debug level. On Plasma's Wayland session
  the token is a Wayland one, which an XWayland window could not use in any case.

Measured on 2026-11-30 on Plasma's Wayland session (Fedora KDE), with `--fake`: the window,
an XWayland one, minimised while a Wayland window of another program was active, then sent
`vix-mix ctl --fake raise`, came back un-minimised and active with the focus
(`_NET_ACTIVE_WINDOW` named it and its `_NET_WM_STATE` read focused), and the attention it
had asked for was let go of at once. KWin took the same request sent the way a pager sends
it no differently. A start from the launcher against the mixer that plays was checked by
hand on Fedora on 2026-11-30, before the merge (handoff 09 step 9). Not measured on its own: a
window that is behind another program's X11 window without being minimised, where KWin
compares the two windows' last user times.

## A frame

`Running::frame`, while the window can be seen ([Pacing](#pacing)), in order: the host's
events (polled through `control::poll`, which tells the control socket's followers when the
setup changed; then `Shell::events`: the backend's state, a toast, a removal with its Undo, a
plugin scan's progress and its end, an editor the host closed); the host's
meters into the window's `Meters`; the open editors served (`EditorWindows::tick`); then egui
runs `ui::draw`, which reads the host and the shell and returns the frame's `Intent`s;
`Shell::dispatch` carries them out against the host; the editors it queued open in windows of
their own (`Shell::open_editors`, each refusal to the toast line); open editors follow their
insert (a new title when it moved or its strip was renamed, closed when it left the setup); the
window's least size follows the content. egui runs one pass a frame, so a gesture is sensed
once and its command sent once. That is a **pass**; while nothing but the meters changes, the
frames after one are **of the meters alone**, with no egui pass ([Two ways to draw a
frame](#two-ways-to-draw-a-frame)).

**egui's viewport facts** (where the window is, its monitor, its title, whether it is
minimised, maximised or focused) are asked of the desktop when one of the window's events may
have changed them (resized, moved, focused, occluded, a new scale) and otherwise at most every
`VIEWPORT_CHECK` (500 ms), and kept in egui-winit's input between frames. egui-winit's
`update_viewport_info` asks each one, and the frame used to call it every frame: on X11 that is
a round trip to the X server per fact; on Windows, taking the input with the facts took 0.07
to 0.1 ms of every frame.

**An `Intent`** is what a gesture asks: `Apply(Command)`, `OpenEditor(instance)`,
`Toggle(anchor)` (open the popover that hangs from it, or close it), `AddChannel(kind)`,
`Undo`, `Favorite { id, on }`, `Rescan`, `Notice(message)` (a control that refused something
itself). A frame never changes the setup it is drawing; the headless tests drive the same
`draw` and `dispatch` the window does.

**`Shell::dispatch`** applies each command through `Host::apply`. A refusal goes to the toast
line as the model words it (each says what to do). The editors of the inserts a command
removes close through the host first. A change that worked says nothing on the toast line:
the console shows it (the insert in its new slot, the ear lit), and a toast that only repeated
what the user just did was noise. A star goes to
`Host::set_favorite` (the host keeps it in `plugins.ron`), Rescan plugins to
`Host::rescan_plugins`.

**`Shell::events`** takes what one poll of the host reported: the backend's state (the
banner), a `Toast` (8 s; it says what to do), a `Removed { message, undo }` (the host's words
with Undo, [Toasts and Undo](#toasts-and-undo)), `PluginScan(progress)` (kept as
`Shell::scan`, which the browser's footer, or the header while the browser is shut, shows),
`PluginsRescanned` (the scan's line goes, and an open browser lists what it found; nothing is
said), `EditorClosed`. The scan runs beside the window, so these are news like any other: each
makes a frame, at most ten a second, and the host asks to be polled every 100 ms while a scan
runs, so a hidden window hears its end too. The setup, the apps, the devices and the
inserts playing as pass-throughs the next frame reads from the host.

**One clock.** The window's clock counts seconds from when it opened (`Running::opened`). Each
frame gives it to egui as the input's time (egui-winit's own clock starts with its state), so
`Shell::now` is the frame's; and each poll of the host passes it to `Shell::events` as the
moment the messages came, and they are stamped with it. A message shows for its whole time
from when it arrived, however long the last frame was before it: the window draws nothing
while the mixer is idle or the daemon is gone.

## Pacing

`pacing.rs`'s `Pacer` says what comes next, as a plain function of what the last frame left
(`pacing::plan`, pinned by its tests), and `app.rs` sleeps the loop until then
(`ControlFlow::WaitUntil`, or `Wait` when nothing is due): a frame, or a serve of the host
without one (the hidden window's tick, or the host's own poll).

- **Seen**: a frame when egui wants one (input, or its `repaint_delay` coming due: a tooltip,
  the toast's fade, a text cursor), straight after a frame that acted or opened or closed a
  popover (what changed shows at once, even with no backend), on a 60 Hz grid while the host's
  `BackendState::live()` (running or simulated) or a `--quit-after-frames` count runs, and at
  least every `EDITOR_POLL` (33 ms) while a plugin editor is open, which serves the editors. A
  frame's slot is when it began, or when it was due if the timer woke it within an interval of
  that, so neither drawing nor the timer's lateness stretches the grid. No frame, input's
  included, comes sooner than `FRAME_INTERVAL` (16.667 ms) after the last slot, so the window
  never draws more than 60 frames a second.
- **Refused**: a frame the surface does not take (lost, outdated, occluded, timed out) still
  takes its slot, so the next waits its interval rather than coming at once, and is tried
  again so what it held reaches the screen; after three refusals in a row the surface is tried
  every `HIDDEN_POLL` (250 ms). Only a frame that reached the screen counts towards
  `--quit-after-frames`.
- **Hidden**: minimised (Windows sends a 0 × 0 `Resized`; the desktop's `is_minimized`, asked
  with the viewport facts) or `Occluded`, the window draws nothing, as the prototype's
  `requestAnimationFrame` stops. The host's events and the open editors are still served,
  without a frame: every `EDITOR_POLL` while an editor is open (its own window may be in view),
  every `HIDDEN_POLL` while the meters would move, so the host's bounded queues keep draining,
  otherwise not until an event. Input does not wake it. Each hidden tick asks the desktop again
  whether the window is minimised, so a window back in view with no event that says so (an
  X11 window under a compositor) draws within a tick; one whose event says so draws at once.
- **The host's own poll** (`Host::next_poll`: PipeWire's news, the debounced save, a removed
  instance's undo running out): every frame serves the host; between frames, seen or hidden,
  the host is served when it asks, never sooner than `FRAME_INTERVAL` after it was last asked
  (so a host that asks at once cannot spin the loop), with no frame unless it brought news,
  and then a frame as soon as the 60 Hz cap allows. A poll never puts off a frame that is due.
  `FakeHost` asks for none: its meters are live, so its frames poll it.
- **A change from outside** (a control request that changed the setup,
  [The control socket](#the-control-socket)): seen, it asks for a frame as input does, under
  the same cap. Hidden, `Pacer::serve_soon` has the host served without a frame as soon as
  the cap allows, a serve already due sooner keeping its time; the hidden window is
  otherwise waiting for nothing, and the host's poll is what tells the socket's followers
  and makes the save due.
- With no backend, no editor, nothing to animate and nothing the host waits for, it is idle.

## The control socket

`control.rs` is the control from outside as the window runs it; the protocol, the clients
and the socket itself are `vixmix-control`'s ([control.md](control.md)).

**Opened** in `resumed`, once the host has booted, by `Control::open(profile, wake)`: the
socket of this run's profile (`control::profile_name`: the configuration profile's name, so
the installed mixer and a debug build each have their own, and `fake` for `--fake`, whose
example console never takes the socket of a mixer that plays). `wake` sends the loop
`Asked::Control` from the socket's threads, once however many requests wait. Once it is open
its path is written into the mixer's lock ([One mixer a session](#the-shell)), where a second
start finds it. When the socket cannot be opened the window runs the same without it, and
the reason goes to the log and to the toast line, because it says what to do: another
window holds it (a second `--fake`, or two mixers given one path in
`VIXMIX_CONTROL_SOCKET`; a second real mixer never gets this far, the lock stops it first),
or the session has no runtime directory. On a platform without Unix sockets there is none
and nothing is said.

**Served** on `Asked::Control`, with no frame: `Control::serve` answers the requests that
wait, at most 64 a wake, against the host. A request is applied with `Host::apply` and
nothing else, and one that names a device is held to the devices `Host::devices` lists. It shows no toast: a refusal is the client's to read, on the line that ends its
answer. It has no undo, as a fader moved in the window has none, and it can remove nothing
([control.md](control.md) § What a write sends), so no editor closes for it. A `raise` comes
back in what `serve` returns (`Served::raise`) and the window brings itself forward
(`desktop::Forward`, [The shell](#the-shell)); it changes nothing of the console and asks for
no frame of its own.

**A change** (`Served::changed`) asks for a frame, which draws it and polls the host; while
the window is hidden it asks for a poll alone ([Pacing](#pacing)). A request that only reads
or follows asks for nothing.

**Told.** `control::poll(host, control)` is the one place the window polls its host: every
frame, every tick between frames and every hidden tick goes through it. When the poll
reports `HostEvent::SetupChanged` or `HostEvent::Devices` it has the service publish, so a
follower hears a change whoever made it: another controller, a gesture in the window, or a
device plugged in or pulled out. A client is answered when
its request is served and told at the poll after, so its answer comes first.

**Closed** on `exiting`, after the editors and before the host: the socket file is removed
and every connection ends.

## The command line

**`vix-mix ctl` is the one use of the command line that is a user's**: it asks the Vix Mix
that is running, over its control socket ([The control socket](#the-control-socket); the
requests are [control.md](control.md)'s). `main` hands it everything after `ctl` before any
flag is read, so it opens no window, boots no host and touches no configuration, and what
follows it is a request, not flags. On a platform without Unix sockets it says there is no
mixer to ask and exits 1.

```
vix-mix ctl toggle /ch/mic/mute
vix-mix ctl set /ch/music/monitor/db -12
vix-mix ctl watch /ch/mic/mute
vix-mix ctl raise
vix-mix ctl -
```

- **Which mixer.** With nothing said, the one that runs under this build's profile
  (`control::profile_name`: the installed mixer for a release build, the `dev` profile's for
  a debug build, `CHIMAERA_PROFILE` and `VIXMIX_CONTROL_SOCKET` honoured as the mixer honours
  them). `--fake` asks `vix-mix --fake`; `--socket <path>` asks the mixer whose socket is
  there. Either comes before the request.
- **One request.** The words after `ctl` are joined into one line and read by the control
  crate's own `parse`, so what is not a request is said at once, in the mixer's words,
  without asking it. The answer's lines go to standard output, one `address value` each, and
  `ok` prints nothing; a write prints what it changed. An address alone reads it.
- **`raise`** asks the window to come forward ([The shell](#the-shell), Brought forward), as
  a second start of Vix Mix does; it prints nothing and exits 0. A word after it is an
  activation token to hand the window.
- **`watch`** prints the values and then goes on: every change as `address value`, and
  `address gone`, a line each, until it is stopped or the mixer quits (which it says on
  standard error, and exits 0). A value that changed and changed back between two polls of
  the host is not printed ([control.md](control.md) § The service).
- **`-`** is the relay: each line of standard input is a request, and everything the mixer
  says goes to standard output as it says it, the greeting first, then each answer with its
  `ok` or `error:` line and each `event` line, word for word. When standard input ends the
  mixer answers what it was sent and closes, and the command exits 0. It is what a program
  starts when it would rather exchange lines with a child than open a socket.
- **How it ends.** 0 when the request was carried out. 1 when the mixer refused it or the
  connection failed, with the refusal on standard error after `vix-mix ctl: `; that includes
  a mixer that did not answer within 5 seconds (a plugin slow to load holds its window's
  thread) and
  one that speaks another protocol number (two builds). 2 when what was written is not a
  request, with what one is and the usage. 3 when no Vix Mix answers at the socket, so a
  script can tell "start it first" from "that was wrong". `vix-mix ctl --help` prints the
  usage and exits 0.
- A reader that goes away (a closed pipe, `| head -1`) ends the command quietly with 0.

With nothing after it, `vix-mix` is the real host, which first takes the mixer's lock and, if
another Vix Mix holds it, asks that one forward and exits 0 ([The shell](#the-shell), One
mixer a session).

The rest is for checks, not users: `--fake` runs against `FakeHost` and never takes the lock; `--quit-after-frames N` (N ≥ 1)
closes the window once N frames have reached the screen and exits 0, logging how long they
took, the rate and how many were frames of the meters alone ("drew 1200 frames in 19.99 s
after the first (60.0 a second), 1137 of them of the meters alone"), which is the headless
proof that the window works and paces at 60 Hz; `--dump-png <file>` draws one
frame of `FakeHost`'s console offscreen and exits 0 without opening a window ([The
capture](#the-capture)). `--dump-png` with `--quit-after-frames` is refused, as is anything
else, with exit 2 and what to write instead.

`--scan-bundle <bundle>` is the plugin scan's, not a user's: the real host boots with
`BootOptions::plugin_scan` set to this program (`std::env::current_exe()`) with
`--scan-bundle`, and runs it once for each bundle it must load, so a plugin that aborts or
hangs while it loads takes only that process down ([plugins.md](plugins.md) § Loading a
bundle in a child process; issue
[#26](https://github.com/thechimaeraproject/vix-mix/issues/26)). If the program cannot name
itself, the scan stays in process and the log says why. `main` handles the flag first, before
any event loop, window, host or configuration is touched: `vixmix_host::answer_scan(bundle)`
writes the bundle's description on one line of stdout marked `vixmix-scan-answer: ` and the
process exits with its code (0 once the answer is written, a bundle that failed included).
The flag without a bundle, or with any other flag, is refused with exit 2. Packaging is
unchanged: it is the same binary.

## The look

`theme.rs` holds prototype v5's look (`docs/design/prototype/index.html`, its CSS) as named
constants, and nothing else in the app spells a colour or a size:

- **`colour`**: `WIN #131416`, `STRIP #212226`, `MIX #26272c`, `WELL #18191b`, `CTL #2c2d32`,
  `CTL_HI #383a40`, `LINE #2a2b2f`, `BLACK #0c0d0e`, `TEXT #eceef1`, `DIM #9a9ea7`,
  `FAINT #62666e`, `ACCENT #5aa8ff`, `MUTE #e5484d`; the CSS's literals by role (`EDGE #000`,
  `ON_ACCENT #06121f`, `ON_MUTE #fff`, `LIVE #4cc46d`, `PEAK #eef0f2` at 0.85, a popover's
  `POPOVER #1d1e21` and its `SHADOW` at 0.6, the browser's `ACTIVE_ROW`, the accent at 22 %);
  a muted fader's bars at 0.4, a dragged insert at 0.3; the meter gradient `METER`, bottom to
  top: `#2c9a55 0%, #4cc46d 48%, #9fcf43 64%, #e2b83a 76%, #e5484d 84%`, red to the top.
- **`size`**: 2-point corners (1 on the bypass square); the hairline and its half-point inset;
  the header 34; the banner's padding and margin; the console's 2-point padding and gaps and
  the 6 before the mixes; the add-channel column 26; a strip 104 (a mix 112), rows 22 / 151 /
  210 / 12 / 20 with 5-point gaps and padding 7 6 8 (450 tall); every inner size the CSS gives
  (the FX header 19, slots 20, toggles 14, faders 20 and 28 with 5- and 8-point bars 6 in from
  each end, the line 2 (3 under the pointer) and its overhang, the triangle 6 × 8, the peak
  line, mute buttons 24 × 20, link 20 × 18, icons 12, 13 and 14, the caret 10); the slot's
  hover controls (16-point buttons, 11-point icons, inset 1 and 2); the drop line (2, inset 2);
  the focus ring; a drag's 5-point start; how near a fader's line a press grabs it (5); how a
  taller strip shares its height (a third to the well, at most 120 more) and the shortest
  faders (120, a 360-point strip); the channels' scroll bar (6 under the pointer, 3 otherwise,
  2 from the bottom); an insert drag's 24-point scrolling edge and its 600 points a second.
- **`pop`**: the popovers' sizes — the 3-point corner and the `0 12px 32px` shadow, where a
  popover opens (2 below, 4 beside, 8 from the window's edge); the panels (270 wide, the name
  row, the 38-point search row, lists at most 300 tall, 24-point rows, tick box, badge,
  headings, the footer and its 22-point buttons); the menu (180 wide, 26-point rows); the
  browser (620 × 440, the 172-point nav, 22-point nav items, 24-point plugin rows with the
  16-point star column and the 128 and 92 columns, the A to Z headings, the 32-point footer);
  the toast (12 from the bottom, its padding and gap, 5 s with an action, 8 s
  for any other message, the 0.15 s fade); the drag ghost (14 and 10 from the pointer, its padding).
- **`font`**: the families and the size each text is set in (title 13, display 11, strip
  name 12.5, FX 10, toggles 9, slots 11.5, scale 9, readouts 10, add column 10, body 12, small
  11.5, name field 12.5, search 13, headings 10, notes 10.5, the browser's columns 11, its
  keyboard hint 10) and the CSS's letter spacing as a fraction of the size.

**Fonts.** egui has no font weights, so each embedded face is a family of its own:
`Proportional` is Plex Sans Condensed 400, `Monospace` is Plex Mono 400, and
`plex-sans-condensed-500`, `-600` and `plex-mono-500` are named families. egui's own fonts
stay behind each Plex face as the fallback for a glyph Plex lacks. `theme::install` sets the
fonts, egui's dark visuals on the window colour, egui's text styles in Plex, and one pass a
frame. Prototype v5 sets nothing in Sans 500 (its 500s are all mono); it is embedded because the
handoff lists it. The MST tag's mono 600 is drawn in mono 500, the heaviest mono embedded.

**Icons.** `icons.rs` keeps the prototype's icon paths verbatim (a 24-unit box, a 1.9-unit
line, round ends), plus a tick for the app checklist, and follows them with egui's painter: a
small reader for the SVG path syntax the icons use (`M L H V A C Z`, absolute and relative,
packed numbers such as `5.9.8`), the `rect` and `circle` elements, arcs and curves as short
polylines, and a dot at each open end for the round line cap. Each icon is a `static` that
reads its path once, the first time it is painted, and keeps the runs; a frame only scales
them. `paint_filled` fills a closed run as a fan from its centre (the browser's starred star).

## What a frame draws

`ui::draw`, top to bottom:

- **The header** (34 points, the window colour, a black bottom edge): the menu button (the
  three lines, lit under the pointer or while its menu is open), the title "Vix Mix" (600, 13),
  and the display centred: cells on black split by hairlines, `48 kHz`, `256 samples`,
  `5.3 ms` (the number in mono 500, the unit faint) and `DSP` with its 36-point bar and
  percentage (`ui::DspCell`): the bar fills to the host's `dsp_load`, its average over a
  quarter second, and a hairline tick in the peak-hold colour marks `dsp_peak`, the worst
  cycle held about a second, its left edge at the peak as a meter's peak-hold line sits on
  its level, pinned at the bar's end above 100 % and not drawn at or below 2 %; the
  percentage is the average (`ui::dsp_percent`), a whole percent from 1 % up and past 100 %,
  `0%` only for none and tenths below 1 % (`0.4%`), in the mute colour while the peak is over
  100 %; the rate drops a needless decimal (`48`, `44.1`), and every number is a dash until
  the host reports a rate, with no tick. While a plugin scan runs and the browser is shut, a
  quiet line at the header's right, sans 11.5 in the faint colour, says how far it is
  (`browser::scan_words`: "Scanning plugins · 3 of 40 · Pro-Q 3.vst3", the count alone between
  bundles, "Scanning plugins" while it walks the folders), cut to the room between the display
  and the edge and left out under 90 points; nothing else moves, and it goes when the scan
  ends. No in-app window buttons: the desktop draws the window's decorations.
- **The banner**, the host's `BackendState::banner()` when it has one, a hairline in the
  mute colour round it: "No audio backend on this platform" on Windows; on Linux PipeWire's
  refusal (`Absent`), the mixer connected but idle with what would drive it (`Idle`), or the
  daemon gone and being reconnected (`Disconnected`). The host's messages go to the toast
  line, and an insert playing as a pass-through is marked on its slot, not in the banner.
- **The console**, filling what is left (`console::Geometry`): black, with each channel strip
  in setup order from the left, the add-channel column (a plus over "ADD CHANNEL" set
  vertically, as `writing-mode: vertical-rl` sets it) while fewer than eight channels exist,
  then Monitor and Master against the right edge. At its natural size (`console::natural_size`:
  900 × 454 for six channels) that is the prototype's layout to the point. Wider, the channels
  stay at the left at their width and black fills the space before the mixes. Narrower than
  the channels need, they scroll sideways in the room left of Monitor, under a thin floating
  bar in the strips' bottom padding (`theme::console_scroll`); Monitor and Master never
  scroll, never shrink and never hide. Every strip takes the height: past the natural 450 the
  FX well takes a third of the extra (at most six more slots) and the faders the rest; below
  it the faders give it up, down to 120 (the scale's six marks still apart), and the well keeps
  its 151 (`strip::Rows::heights`).
- **The open popover** over the console, and **the toast line** over everything.

A **channel strip**: the header (the mic icon for a hardware input, four squares for an app
channel, the name in 600 cut with an ellipsis when long, the live dot green for a hardware
input or an app channel with a running app, else faint); the FX well (FX, MON and MST lit in
the accent when the chain feeds that mix, each insert with its bypass square, filled when on,
its name faint when bypassed, then "+ Add plugin"; an insert the host plays as a pass-through,
its plugin missing or not set up (`Host::problems`), has its square outlined and its name in
the mute colour, and says the host's why and what to do under the pointer); two faders with the scale between (`+6, 0,
6, 12, 24, 48` at the taper's positions 1, .84, .70, .56, .36, .14, the 0 a shade brighter);
the readouts (`taper::format_db` in mono 500, struck through and faint when muted); and the
Monitor mute, the link toggle and the Master mute. A **mix strip**: the header (headphones or
bars, and on Monitor the MST tag while Master is previewed), the FX well, one wide fader beside
its scale, the readout, the mute and, on Master, the ear (accent when previewing).

A **fader** (the kit's `meter_fader`, styled from `theme.rs`): two meter bars 6 points in from
the column's ends, position 0 at the bottom and 1 at the top; each bar is the gradient up to its
level and black above, with the peak-hold line; the fader line across the bars at the send's
position and its triangle pointing in; muted, the line and triangle are faint and the bars at
0.4. The **scale** is the kit's `paint_scale` over the marks `+6, 0, 6, 12, 24, 48` given in
decibels, each a point of the taper's table, so each sits exactly on its position.

**Meters** (`meters.rs`): a host's linear peak reads at `taper::db_to_position` of its
decibels (anything at or below 0.0001 is silent; the kit's `meter_position` through
`Prototype`, the model's taper as the kit's `Taper`), so a level at 0 dB sits on the scale's 0
beside a fader at unity, as the prototype's `dbToPos(amp2db(a))`. Each bar (the kit's
`PeakHold`) keeps its peak: a louder frame takes it at once; otherwise it holds 900 ms, then
falls 0.006 a frame, never below the level. The window keeps the `Meters` between frames on
its own clock.

### Two ways to draw a frame

`meters_frame.rs`. The meters move sixty times a second and, most of the time, nothing else
does; egui's pass over the whole console is most of a frame's own work. So there are two ways
to draw one, and the second is taken only when it can be shown to draw what the first would.

- **A pass**: egui runs `ui::draw` over the whole window, as [A frame](#a-frame) says. Its
  output is kept (`meters_frame::Kept::from_pass`): tessellated a run at a time, each fader
  a run of its own and the console between them in runs of their own, so the window draws
  exactly the triangles egui's whole tessellation would, in the same order with the same
  clips, only in more meshes. Each fader is found in egui's output between two markers its
  painting is wrapped in (`meters_frame::mark`: a `Shape::Noop` whose clip rect has no area,
  so the tessellator skips it and the look gate's capture is unchanged), and recorded as it
  was painted (`fader::Painted`: its column, side, size, position, mute and whether it was
  hot). Each is then painted again from that record and the same bars by the kit's own
  painter (`fader::paint`, the kit's `paint_meter_fader`, which its `meter_fader` paints
  with), on a context of its own, and must come out exactly the shapes egui output for it.
- **A frame of the meters alone** (`Kept::meters`): each fader whose bars (level and peak
  line, left and right) moved since it was last drawn is painted again in the same way with
  the window's `Meters`, tessellated, and its primitives put in the place of its old ones;
  the rest of the kept tessellation is drawn as it is. Whatever egui painted after a fader (a
  popover, the browser, a menu, a toast, a dragged insert, a tooltip) stays after it, so the
  meters stay under it. Everything the `Meters` feed is a fader's bars: the levels and the
  peak-hold lines with their hold and fall. The header's DSP bar is the host's stats, not the
  meters.

**The rule** (`Kept::holds`, and `Running::changed` in `app.rs`). A frame is of the meters
alone only when all of these hold; anything else is a pass:

- the last pass found every fader between its markers, in the order painted, and each
  painted again was exactly its own shapes (else the record is not the paint: a kit or egui
  that paints differently makes every frame a pass, never a stale one);
- egui asked for no repaint after it (`repaint_delay` is never: no tooltip coming, no
  animation, no text cursor blinking, no toast on the line, no insert being dragged),
  and it was not one of the window's first two passes, over which egui lays out its panels;
- the frame's input holds no event and no file hovered or dropped, and the same screen,
  scale, focus, theme and viewport facts as the pass's (only its time moved);
- the host's `stats()` are the numbers the header drew (the rate, the quantum, the DSP load
  and its peak, the xruns: they move with no event, the load four times a second);
- and since the pass the window has dropped nothing it kept: it does that when a poll of the
  host reported anything (the setup, the apps, the devices, the backend's state, the
  problems, a toast, a removal, a rescan, an editor closed), whenever control requests were
  served, when a window event reached egui, when the window was shown, hidden, moved or
  resized or its scale changed, and when the pass's gestures asked anything (`Intent`s, which
  change the setup, the popover, the toasts or the editors).

The pacing does not change: a frame of the meters alone comes when a pass would, takes its
slot, counts towards `--quit-after-frames` when it reaches the screen, and asks for no repaint,
as the pass it follows did not. A hidden window draws neither.

## Gestures

Every control answers the pointer as the prototype's CSS and handlers do: the hand cursor
over what presses, `ns-resize` over a fader, a grab hand over a slot; the `:hover` faces (a
header, a slot and "+ Add plugin" on the control face, a mute or the ear on `CTL_HI` with
bright ink, the link bright, the add column on the strip's face); tooltips from the
prototype's `title`s. After a Tab the focused control shows a 1-point accent ring
(`:focus-visible`); a press of the pointer hides it again. Enter or Space presses a focused
button.

| Gesture | Command |
|---|---|
| Press a fader's column away from its line (farther than `FADER_GRAB`, 5 points): it jumps to the pointer, and takes the keys | `SetSend { ch, mix, position }` (a linked channel's other send moves in the model), `SetMixLevel` on a mix |
| Drag a fader: the position moves by the pointer's travel over the bars' height, from where it was (from where the press jumped it, or from the line when the press was on it); Shift a fifth as far | the same, each move |
| Double-click a fader | the same at `taper::UNITY` |
| With a fader focused (a press gives it the keys): Up or Right, Down or Left 0.01 (Shift 0.002), Home 0, End 1 | the same, from where the last key left it; the arrows never move the focus |
| A mute; the link; the ear | `SetMute`, `SetMixMute`; `SetLink`; `SetPreview` |
| MON, MST | `SetChainRouting { ch, mix, on }` |
| A slot's square; Space on a focused slot | `SetInsertEnabled { instance, enabled }` |
| A slot's gear; double-click a slot; Enter on a focused slot | opens its editor |
| A slot's bin; Delete or Backspace on a focused slot | `RemoveInsert { instance }`, with Undo |
| Alt with Up or Down on a focused slot | `MoveInsert` one place within its strip; Up or Down alone moves the focus |
| Drag a slot (5 points) and drop on any strip | `MoveInsert { from, to, copy }`, `copy` while Ctrl (or Alt) is held at the drop; nothing where it already is |
| A strip's header | its popover: a channel's source panel, a mix's output panel |
| "+ Add plugin" | the plugin browser, beside it |
| The add column | its menu: App channel, Hardware input |
| The menu button | the menu: Preferences, Rescan plugins |

**The insert drag** (`drag.rs`): the slot stays put at 30 %, a ghost beside the pointer reads
the plugin's name ("+ Copy" before it in the accent while Ctrl or Alt is held), and the strip
under the pointer — anywhere on it — shows where the insert would land: a 2-point accent line
before the first insert whose middle is below the pointer, or before "+ Add plugin", and a
1-point accent outline round its list when it is another strip's. Only what shows of a strip
takes a drop: a channel scrolled under Monitor is not where Monitor is. Escape cancels; a drop
outside every strip does nothing. Starting a drag closes the open popover.

**The channels** scroll sideways (`console::Scroll`, kept in `Gestures`) with the wheel over
them, plain or with Shift, and with their bar; a press never drags them, so a fader's drag
stays the fader's. A well that can scroll takes the wheel first, and the channels the rest. A
channel just added is scrolled whole into view before its panel opens; a Tab that moves the
focus into a channel not wholly in view scrolls it in (once: the wheel may scroll away from it
again). An insert dragged within 24 points of either edge of the channels' view scrolls them
that way, 600 points a second.

**The well** scrolls with the wheel when its inserts are more than it holds (the charter: no
cap on plugins per strip); a chain that fits is laid out without a scroll area, which would
cost every frame for nothing. A slot under the pointer, or with the focus inside it, shows its
gear and bin over its right end.

## Popovers

One at a time, each hanging from what opened it (`popover::place`): below it with the left
edges lined up (a header, the menu button), or beside it to the right — to the left when the
right has no room — (the add column, "+ Add plugin"), always 8 points inside the window. It
hangs from what shows of its anchor, so it follows a channel's header as the channels scroll,
and closes, sending what it holds (a name being typed), once the header has scrolled wholly
out of view. A
press outside a popover and outside what it hangs from closes it, and still lands on what was
pressed; Escape closes it and gives the focus back to what it hangs from; its own anchor
toggles it. Popovers show at once (no fade), with the prototype's face, outline, 3-point
corner and shadow. Each kind's first appearance is drawn unseen for one frame (egui sizes a
new area first).

A panel opens with the focus on its first control, as the prototype's `openSource` puts it: the
name field of a channel just added, an app channel's search field, or the checked radio of a
list of inputs or outputs (the first row when none is checked). A list of radios (the inputs,
the outputs, the quanta) answers the keys as a browser's radio group does: Up and Down move to
the row before or after, round the ends, and pick it (the command a press of it sends); Space
picks the focused row; the arrows stay in the group rather than moving the focus to the console
under the popover. A panel's list (the apps, the inputs, the outputs) opens at its top: every
channel's panel, and each mix's, shows the same list, which would otherwise keep where the last
one was scrolled. A row the focus reaches scrolls into view at once, as the prototype's
`focus()` scrolls it: the checked radio a panel opens on, the arrows' pick, a row or a plugin
folder's bin that Tab reaches; so the focus, and what the arrows pick, are always on a row the
list shows. A panel takes the focus on its first frame drawn to be seen: on a kind's first
appearance that is the frame after the unseen one, whose disabled rows cannot hold a focus.

- **The source panel** (270 wide), under a channel's header: the name field (the header shows
  what it holds as it is typed; `Rename` is sent once, when the panel closes, and not at all
  when the name is unchanged or blank); for an app channel a search field ("Find an app") and
  the checklist from `Host::apps`, "Playing now" then "Seen before", each app with its tick
  box, its initial, its name (`AppRef::label`, which the search matches too; faint when not
  playing) and "in <channel>" when another channel has it — a tick sends `SetSource { ch, Apps(..) }` with the app added (the model takes it out
  of the other channel) or taken out; for a hardware channel the inputs from `Host::devices`
  as radios (`SetSource { ch, Hardware(Some(device)) }`), the one in use first and marked "not
  connected" when it is absent; then Remove channel (`RemoveChannel`, with Undo) and Done. A
  channel just added opens its panel with the name selected, ready to type over. An empty
  list says why ("No app has played yet: play one and it shows here.", "No app matches.",
  "No input is present: connect one and it shows here."). A name or a search takes at most
  64 characters.
- **The output panel**, under a mix's header: its name, the outputs as radios
  (`SetMixDevice`), "No device" first on Master (`SetMixDevice { mix: Master, device: None }`),
  "Apps can also record Master as an input.", Done.
- **The add-channel menu** (180 wide), beside the add column: App channel, Hardware input
  (`AddChannel { kind }`).
- **The menu**, under the menu button: Preferences, and Rescan plugins
  (`Host::rescan_plugins`, the menu closing; the scan runs beside the window, the header or the
  browser saying how far it is, and the toast line shows only what the host says at its end,
  a bundle that failed or a plugin gone missing).
- **The preferences** (270 wide): the quantum asked of PipeWire as radios (128, 256, 512
  samples; `SetPrefs`), the extra plugin folders each with its bin, a field and Add for
  another (`SetPrefs` with the folder added or removed, the rest kept; a folder takes at most
  1024 characters; Tab goes from the field to Add and Shift+Tab back, as they read), Done. It
  holds at most 16 folders, the model's bound (`Prefs::MAX_PLUGIN_DIRS`, which `SetPrefs` keeps
  too): an Add past that sends nothing, keeps the folder in the field, and says on the toast
  line to remove one first. On Linux a Login heading follows with Start at login as a tick row
  ([The shell](#the-shell) § Start at login) and "The desktop's Autostart settings list the
  same entry."; Tab goes from Add to it and on to Done, as they read. Under `--fake` a note
  stands in its place. Then Done.

## The plugin browser

`browser.rs`, 620 × 440, beside the "+ Add plugin" that opened it. Search-first: the field
has the focus ("Search 42 plugins by name, maker or type", the hint "↑ ↓ to pick · Enter to
add" at its right). Typing searches every plugin, ranked as the prototype ranks: the name
starts with it, then contains it, then the maker, then the type, each group by name; the match
in the name is drawn in the accent, and All plugins is lit. Up and Down pick a row (the picked
row on the accent at 22 %, scrolled into view); Enter adds it. The list and the nav start at
their tops when the browser opens, from whichever strip, and the list does again whenever the
query or the filter makes a new list, as the prototype builds its list again with the first row
picked: the row Enter adds is always one the list shows. Both scroll at once rather than eased,
as the prototype's `scrollIntoView` does, so a scroll still under way never pulls a list that
started again back down. With the field empty the nav picks the list: Favorites, Recent and All
plugins with their counts, then "Type" with each type the catalog has, in the prototype's
order, and "Maker" with each maker by name, each with its count; All plugins is grouped A to Z
(`#` for a name that starts with no letter); Recent keeps its own order, the rest are by name.
A row's star toggles the favourite through `Host::set_favorite`, which keeps it (the starred
star filled in the accent); a press on the row, or Enter, sends `AddInsert { strip, plugin,
at: len }` (the plugin as the catalog names it: id, bundle, name) and closes the browser. The
footer says where it goes: "Adds to **<strip>**, slot N", and at its right, while a plugin
scan runs, how far it is in the header's words (faint, cut to the room left). An empty list
says "No installed plugin matches “…”.", or, while a scan runs, "The plugin scan is still
looking: what it finds is listed here when it ends." (`browser::STILL_SCANNING`), which is what
a first start's browser shows before its first scan has ended.

**Failed bundles.** When the host lists bundles the last scan could not read
(`Host::failed_plugins`), the nav has "Failed" with their count after All plugins. Its list
starts with a note, wrapped to the list (`browser::FAILED_NOTE`: "These bundles could not be
read, so none of their plugins can be added. Fix or remove each; Rescan plugins (menu) tries
them again."), then a row per bundle: no star, its file name in the dim colour where a name
goes, and why in the faint colour across the maker and type columns, cut to the row, the whole
reason (which ends with what to do) on hover. A row senses the pointer only: a press adds
nothing and Enter has nothing to add; a search never lists a failed bundle. A rescan that read
every bundle takes the entry away, and a browser left on Failed goes back to All plugins.

**A real catalog has hundreds of plugins** (this machine's: 915 from 322 bundles), so the
browser does not build its list every frame. The list (as indexes into the catalog's plugins)
and the nav are kept from frame to frame and built again only when the query or the filter
changes, or the catalog does: a rescan (`HostEvent::PluginsRescanned`, which `Shell::events`
passes on with `Browser::forget`), a star (the favourites' count), an add (the recent list),
with the count of plugins kept as a guard. Each name is lower-cased once for the sort, not at
every comparison. In the nav and the list only the rows in view, and those within
`pop::LIST_REACH` (a row and a heading) past each edge, are drawn and sensed; the rest only
take their space. A row or nav item that takes the focus scrolls into view at once, so Tab
walks the whole list, out of view included; Up and Down scroll the picked row in as before.
A row or nav item that holds the focus is sensed wherever its column is scrolled, with the one
before and after it, because egui drops the focus from a widget missing for a frame: the wheel
cannot take the focus away, and Tab and Shift+Tab go on from it.
Timed with that catalog in the headless harness (`ui::draw` and `Shell::dispatch`, on Linux),
a frame with the browser open went from 3.15 ms to 0.48 ms in a debug build (1.14 to 0.16 in
release), against 0.23 (0.08) with it closed; a keystroke, which builds the list again, 0.94
(0.41).

## Toasts and Undo

`toast.rs`: one message at a time at the bottom of the window, centred, on the control face
with a black outline, fading in and out over 0.15 s; a new message takes the old one's place,
and the old one's Undo with it. A message wider than the window wraps; each is laid out before
it is placed, so it is centred from its first frame.

Removing an insert or a channel shows the host's words ("Removed Pro-C 2 from Mic", "Removed
channel Music": `HostEvent::Removed`) with Undo for the host's `UNDO_TOAST` (5 s, the
prototype's). Undo applies the one command the host handed out with it: `RestoreChannel { at,
channel }` puts the channel back at its place with its ids, chain and instances,
`RestoreInsert { to, insert }` the insert in its slot, bypassed if it was; the host lends the
instance it kept, its state and a reverb's tail included. A refusal (the console is full again,
the strip it belonged to has gone) goes to the toast line in the model's words. The Undo dies
with its toast; the host keeps the removed instances a little longer than the toast shows.

## Editor windows

`editors.rs`, Vix's `open_editor` and `EditorWindow` as the model: one winit window per open
editor, which the plugin draws into itself (egui never does), titled "<plugin> · <strip> ·
slot N" and named for the desktop as the console's window is ([The shell](#the-shell)).

- **Open** (the gear, a double-click, Enter): a window is made hidden and fixed-size, its raw
  handle goes to `Host::open_editor`, and the window takes the size the plugin asks for and
  shows. Opening an editor that is open raises its window. A refusal (no editor, `FakeHost`'s
  "run with the real host to open a plugin's editor", a Wayland handle on Linux) drops the
  window and goes to the toast line. At most 16 are open at once.
- **Resize**: `Host::tick_editors`, every frame or hidden tick while one is open (at least
  every 33 ms), names the instance that asked; its window takes the size. When the window says
  it has a new size (`WindowEvent::Resized`), its plugin is told through `Host::resize_editor`
  (the kit's resize is asynchronous: the plugin knows the size its window took only once told;
  change request 10). Not passed on: a size with no area (Windows reports 0 × 0 for a
  minimised window), a size the window has left already (winit reports the size a window was
  made at after it took its plugin's), and the size the plugin has already (the one it opened
  at, or was last told). So it cannot go round: a `Resized` never resizes a window (only a
  plugin's request does), and a plugin told the size it asked for that asks for it again
  leaves the window as it is and is not told again.
- **Close**: always through `Host::close_editor` before the window goes — the window's close
  button, the insert's removal (the shell closes it before the command), the insert leaving the
  setup any other way, the window closing at exit — and an editor the host closed itself
  (`HostEvent::EditorClosed`) loses its window.
- Each opens, resizes and closes with an `info` log line, which a by-hand pass reads.
- **Made by an `Opener`, driven through `EditorWindow`**: the event loop makes winit windows in
  the app, and `EditorWindow` is what the editors ask of one (its id, its raw handle, a size,
  the size it has, show, a title, raise), so the tests open, resize, follow and close editors
  with no event loop (`test_support::FakeWindows`, against a `Recorder` that opens editors as a
  real host does and keeps every call).

## What the window needs from the host

The window codes against the `Host` trait as it is. What it lacked, the build map's change
request 10, round 1 built (handoff 09, [#11](https://github.com/thechimaeraproject/vix-mix/issues/11)):
`Host::resize_editor(instance, size)`, which the editor windows call (§ Editor windows), and
the bound on the extra plugin folders in the model (`Prefs::MAX_PLUGIN_DIRS`, which `SetPrefs`
keeps and the preferences read). Change request 17
([#16](https://github.com/thechimaeraproject/vix-mix/issues/16)) added what the scan beside
the window needs: `HostEvent::PluginScan(ScanProgress)` and `Host::failed_plugins()`.

## The capture

`--dump-png <file>` (`capture.rs`) is the look gate's capture: it makes `FakeHost`, steps its
simulated meters 2.5 seconds a 60 Hz frame at a time (so the peak-hold lines stand above the
levels), runs `ui::draw` at the console's natural size and 2 pixels a point (the prototype's
screenshot is a 2× capture), paints it through `gpu::upload` and `gpu::encode` into an
`Rgba8Unorm` texture on any adapter (`WGPU_BACKEND` is honoured), reads it back, and writes an
8-bit RGBA PNG: 1800 × 976 for the example console. It needs a GPU adapter and no window or
display. `FakeHost` is seeded, so the same adapter draws the same PNG every run; with the
gestures built it still draws the look gate's PNG byte for byte, because nothing is pressed,
and with the faders' markers for the frame of the meters alone too (checked 2026-11-30 on the
RTX 3090), because the tessellator skips them.
`docs/design/prototype/egui-look-gate.png` is its output, beside the prototype's
`screenshot.png`:

```
cargo run -p vix-mix -- --dump-png docs/design/prototype/egui-look-gate.png
```

It was retaken on 2026-11-10, when the DSP cell gained its peak tick (issue 25): the capture
at master first matched the old file byte for byte, and the new one differs from it in 16
pixels alone, the tick (1 × 4 points at 2×) three percentage points of load (about a point on
the 36-point bar) past the bar's fill, `FakeHost`'s peak above its load. Nothing else moved.

With the scan's progress line and the browser's failed bundles built (2026-11-30, [#16](https://github.com/thechimaeraproject/vix-mix/issues/16)) the capture still
matched the file byte for byte: neither shows until a scan runs or one has failed, and the
capture's `FakeHost` never rescans.

## Verification

`cargo test -p vix-mix`, headless on both CI legs (egui runs without a window or a GPU).

**The gestures** (`acceptance.rs`, on `test_support::Harness`: `FakeHost`'s example console in
`ui::draw` and `Shell::dispatch`, as the window runs them, the host polled before each frame
into `Shell::events`, with every call to the host recorded; each test asserts the command its
gesture sent, and what is in view is what the last frame painted whole inside its clip,
`Harness::whole`):

- faders: `a_fader_drag_moves_the_send_by_the_pointers_travel`,
  `a_press_away_from_the_line_jumps_the_fader_there` (a send and a mix, a quick click and a
  press held; below the travel, the bottom), `a_press_on_the_line_grabs_it_where_it_is`,
  `a_drag_after_a_jump_goes_on_from_where_it_jumped` (and with Shift),
  `a_double_click_away_from_the_line_lands_on_unity`,
  `with_shift_a_drag_moves_a_fifth_as_far`,
  `on_a_linked_channel_the_other_send_moves_with_it`,
  `a_double_click_puts_a_fader_back_at_unity` (a send and a mix),
  `the_keys_step_a_focused_fader` (Up, Shift+Down, Right, Home, End; the focus stays);
- buttons: `mute_link_and_the_ear_toggle`, `mon_and_mst_choose_which_sends_take_the_chain`,
  `the_square_bypasses_an_insert`;
- the drag: `an_insert_dragged_within_its_strip_moves_there` (and dropped where it is, or not
  moved far enough, sends nothing), `an_insert_dragged_to_another_strip_moves_or_with_ctrl_copies`,
  `a_drag_shows_its_ghost_and_escape_cancels_it`;
- the browser: `the_browser_searches_and_enter_adds_the_first_hit` (type, Down, Enter),
  `the_browser_nav_filters_and_a_star_toggles_a_favourite` (the star reaches
  `Host::set_favorite`), `the_browser_s_arrows_reach_a_row_out_of_view_and_enter_adds_it`
  (Down to the last row, which scrolls in; Enter sends its `AddInsert`),
  `tab_walks_the_browser_s_list_into_rows_out_of_view` (Tab from the search field reaches the
  last row, and it scrolls in), `an_open_browser_lists_what_a_rescan_found` (a plugin renamed
  by a rescan, as many as before, takes its new place A to Z),
  `typing_after_a_scroll_shows_the_first_hit_that_enter_adds` (wheeled to the end, "e" shows
  EchoBoy at the top, and Enter adds it),
  `typing_while_a_picked_row_scrolls_in_still_shows_the_first_hit`,
  `the_browser_opens_at_the_top_of_its_list_and_nav_on_any_strip` (wheeled to the end, closed,
  opened from Mic: the A heading, Airwindows Consolidated and Favorites show, and Enter adds
  Airwindows Consolidated), `a_nav_filter_picked_after_a_scroll_shows_its_first_row` (Dynamics,
  longer than the list with twenty more compressors),
  `a_focused_row_or_nav_item_keeps_the_focus_out_of_view_and_tab_goes_on_from_it` (Favorites,
  then the first row, wheeled out of view keep the focus; Tab goes to the row's star, which
  scrolls it in, then to the next row; Shift+Tab from a row out of view, to the star before it);
- the source panel: `an_app_ticked_in_one_channel_leaves_another`,
  `an_app_search_that_finds_nothing_says_so`, `a_hardware_channel_picks_its_input`,
  `the_name_field_renames_once_when_the_panel_closes`,
  `a_panel_s_list_opens_at_its_top_on_any_channel` (Music's app list scrolled, then Browser's
  panel: its first heading where it was);
  the output panel: `the_output_panel_picks_a_device_and_master_can_have_none`;
- remove and Undo: `removing_an_insert_shows_undo_and_undo_puts_it_back` (its editor closed
  through the host first; Undo sends the host's `RestoreInsert`, the same insert back),
  `a_bypassed_insert_comes_back_bypassed_and_undo_dies_with_its_toast`,
  `removing_a_channel_shows_undo_and_undo_brings_it_back` (`RestoreChannel`, back at its
  place), `an_undo_the_host_refuses_says_why_on_the_toast_line`;
- the rest: `a_press_outside_or_escape_closes_a_popover`,
  `the_add_column_adds_a_channel_and_opens_its_panel_to_name_it`,
  `the_gear_or_a_double_click_asks_for_the_insert_s_editor`,
  `a_refusal_reaches_the_toast_line_with_its_fix`, `a_long_chain_scrolls_in_its_well`,
  `the_preferences_ask_for_a_quantum_and_take_plugin_folders` (and Rescan plugins asks the
  host, says what the catalog holds, and leaves a warning of the host's on the line),
  `the_preferences_hold_at_most_sixteen_plugin_folders`,
  `start_at_login_writes_the_autostart_entry_and_takes_it_away` (an entry in a folder of the
  test's own: off with none, on writes it and the switch reads the file again, off removes it,
  sends the host nothing; an entry made while Preferences was closed shows as on),
  `start_at_login_that_cannot_write_says_so_on_the_toast_line` (and stays off),
  `tab_goes_from_add_to_start_at_login_to_done_as_they_read` (Space on the row turns it on;
  Shift+Tab back), `start_at_login_is_a_note_under_fake_and_absent_where_there_is_no_autostart`,
  `tab_goes_from_the_folder_field_to_its_add_button_as_they_read` (and Shift+Tab back; Add
  reached by Tab shows the focus ring, read from the frame's outlines, `Harness::outlines`, and
  loses it with the focus; Enter on Add adds the folder typed),
  `the_window_keeps_room_for_the_header_over_a_narrow_console` (the least size, against
  `Shell::least`),
  `an_editor_the_host_refuses_says_why_on_the_toast_line_and_keeps_no_window` (`FakeHost`'s
  refusal, word for word),
  `a_panel_opens_with_the_focus_on_its_checked_radio_and_the_arrows_pick` (an input panel and
  Master's output panel: Down, round the end, Space, Up to "No device"),
  `a_panel_shows_the_radio_it_opens_on_and_each_row_the_keys_reach` (thirty more inputs and
  outputs, `Recorder::devices`: Synth on the last input opens with it shown; Down round to the
  first and Up round to the last scroll to them; Tab walks every row, each shown; Master on its
  last output, then round to "No device", shown),
  `shift_tab_through_sixteen_plugin_folders_shows_each` (from the folder field back through the
  bins, the last first, each folder shown),
  `an_insert_playing_as_a_pass_through_is_marked_and_says_why`,
  `the_banner_says_when_the_mixer_is_idle_or_the_daemon_is_gone`;
- the window's size: `a_taller_window_gives_the_well_a_little_more_and_the_faders_the_rest`
  (and the mute and a fader answer where they now are),
  `a_shorter_window_keeps_all_six_scale_marks_apart` (at the least height),
  `a_wide_window_keeps_the_channels_left_and_the_mixes_at_its_right_edge`,
  `a_narrow_window_scrolls_the_channels_and_keeps_monitor_and_master_whole` (eight channels:
  the wheel to the end, the last channel and Master answer, Shift with the wheel back, the
  wheel over Master scrolls nothing),
  `adding_a_channel_in_a_narrow_window_scrolls_it_into_view_with_its_panel`,
  `tab_to_a_channel_out_of_view_scrolls_it_in`,
  `a_popover_follows_its_header_and_closes_sending_its_rename_when_scrolled_out`,
  `a_drop_over_monitor_lands_there_not_on_the_hidden_channel_under_it`,
  `an_insert_dragged_to_the_views_edge_scrolls_the_channels`;
- the clock: `a_host_message_after_a_quiet_spell_shows_for_its_whole_time` (a host's toast
  polled 20 s after the last frame shows, still shows 7 s on, and is gone after its 8 s),
  `a_rescan_that_holds_the_window_still_shows_the_hosts_warning_for_its_whole_time` (a rescan
  answered 5 s after the frame that asked shows the host's warning for its 8 s from the
  answer);
- the plugin scan: `a_rescan_says_how_far_it_is_in_the_header_or_the_open_browser_and_lists_what_failed`
  (Rescan plugins from the menu: one line at the header's right, the right side of the
  centre, reading `scan_words` of what the host told, " of 6 · " in it, no popover; the next
  bundle moves it on; with the browser open the line is in its footer and not in the header;
  at the end no line is left, Failed lists "Old Tape Echo.vst3" under its note with its reason,
  a press on it sends nothing and the browser stays, and a search does not list it),
  `an_empty_list_says_the_scan_is_still_looking` (a search that finds nothing says the scan is
  still looking only while one runs).

**The parts:**

- `main.rs`: the flags parse and default to the real host running until closed; every refusal
  names what to write instead (`--scan-bundle` without a bundle, or beside another flag,
  included); the real host scans each bundle it loads in this program with `--scan-bundle`
  and the scan's 60-second timeout.
- `tests/scan_bundle.rs`, the binary itself (`CARGO_BIN_EXE_vix-mix`): `--scan-bundle` on a
  bundle described by its `moduleinfo.json` answers on one marked line and exits 0; on a path
  that is not a bundle it answers with that failure and exits 0; without a bundle it is
  refused with exit 2 and what to write. The bundle carries no binary because
  `cargo test -p vix-mix` does not build the plugins crate's test plugins; loading one in the
  child, and one that aborts there, are `vixmix-plugins`' tests through the same
  `answer_scan`.
- `theme.rs`: every character the console prints comes from the Plex face itself in all five
  families, and the check catches a fallback; the plain families are Plex with egui's fonts
  behind it.
- `icons.rs`: every icon reads and draws inside its box, read once and kept; the path reader
  follows the SVG grammar.
- `strip.rs`: a strip's rows are the prototype's heights inside its padding; a taller strip
  gives its well a third and its faders the rest, a shorter one shortens its faders to their
  least and keeps its well; a fader at unity
  sits on the scale's 0, its ends 6 in; the header names the source as the prototype does.
- `console.rs`: the example console is 900 × 454 and eight channels drop the add column; the
  strips sit in setup order with the add column before the mixes, nothing to scroll at the
  natural size; a wider console keeps the channels left and the mixes at its right edge; a
  narrow one scrolls its channels and keeps both mixes whole; its least size is one channel,
  both mixes and the shortest faders; revealing a channel scrolls it whole into view and no
  further; the live dot follows hardware or a running app.
- `drag.rs` (also): a strip partly out of view takes a drop only where it shows.
- `drag.rs`: a drop lands before the first insert whose middle is below the pointer; dropping
  an insert where it is sends nothing and a copy always lands.
- `popover.rs`: a popover opens below or beside its anchor and stays on screen; ticking an app
  adds it once and unticking takes it out; closing the source panel renames only when the name
  changed.
- `browser.rs`: a search ranks name starts, then contains, then maker, then type; the nav
  counts favourites, recent, types and makers in order, and All plugins sort by name, case
  aside; All plugins group by their first letter.
- `toast.rs`: a toast shows for its time and its Undo goes with it.
- `editors.rs`: an editor window is titled plugin, strip and slot; it opens hidden at 640 ×
  480, takes the size its plugin asks for and shows, and opened again is raised; a refusal
  (the host's, no window, no handle, an insert gone) keeps no window and says what to do; at
  most sixteen open; a resize request goes to the window of the editor that asked; the size
  its window took is told to its plugin once (asked for again, it is not told again), and a
  size with no area or one the window has left is not told; its close
  button closes the editor through the host first; one the host closed loses its window without
  a second close; renamed with its strip, and closed through the host once its insert leaves
  the setup; at exit each closes through the host in the order it opened.
- `pacing.rs`: a seen window with moving meters draws on a 60 Hz grid (a late timer counts from
  when it was due); a refused frame takes its slot, so the next waits an interval; a surface
  that keeps refusing is tried four times a second; a hidden window draws nothing and serves
  the host slowly (an editor's rate while one is open; nothing at all with nothing to serve;
  input does not wake it); minimised, zero-sized or covered is hidden; an idle window waits,
  and egui or an act wakes it no faster than 60 Hz; input draws as soon as the cap allows;
  an idle window serves the host when it asks and draws only for news, a host that asks at
  once waiting an interval; a poll never puts off a frame, and news waits for the cap (and
  draws nothing hidden); a hidden window serves the host when it asks sooner than its tick;
  a change from outside serves a hidden, idle window at once and then when the host asks
  (its save), a second change no sooner than the cap, and one asked for twice keeps its time.
- `control.rs`, on the `Harness`, whose own poll is `control::poll` and whose control has no
  socket, with clients brought in as the socket's threads bring them:
  `a_request_for_a_mute_sends_the_command_the_mute_button_sends` (the button's `SetMute`,
  then the same switch from outside, and a plugin's bypass and a mix's level by the names on
  the console, each the one command the host is sent);
  `a_change_from_outside_shows_in_the_window_at_its_next_frame` (Monitor's readout reads
  −12.0 after a request set it, the request saying a frame is wanted, a read saying none);
  `a_refused_request_is_the_clients_to_read_and_shows_no_toast` (an address that names
  nothing never reaches the host, the model's own refusal comes back word for word, and the
  toast line stays empty); `a_click_in_the_window_reaches_a_client_that_follows_it` (and one
  on another channel does not); `fake_runs_under_a_name_of_its_own`;
  `a_request_for_a_device_sends_the_command_its_panel_sends` (the output panel's
  `SetMixDevice` for Master, then the same device for Monitor from outside, written as it
  is described; a hardware channel's input as its source panel sends it; an app channel
  refused without the host being asked);
  `a_device_unplugged_reaches_a_client_that_follows_the_list_or_the_strip` (the host's
  `Devices` event is `gone` on the list and `present false` on Monitor);
  `raise_is_handed_to_the_window_and_sends_nothing_to_the_host` (`ok`, the token in
  `Served::raise`, no frame asked for, no command, no toast).
- `session.rs` (Linux), with the manager's environment and the sockets scripted:
  `a_display_that_appears_on_the_third_poll_is_taken_with_its_xauthority` (two sleeps of
  250 ms), `a_display_that_never_appears_ends_the_wait_at_its_bound_with_what_to_do`,
  `a_manager_that_cannot_be_asked_ends_the_wait_at_once`,
  `a_read_that_fails_is_tried_again_and_named_if_the_wait_runs_out`,
  `a_display_whose_socket_is_gone_is_not_believed`,
  `wayland_alone_waits_a_moment_for_xwayland_then_goes_on_without_it`,
  `quoted_values_are_read_as_systemctl_meant_them` (`$'…'` with escapes, `'…'`, `"…"`),
  `only_a_process_systemd_started_itself_waits` (the unit's own pid waits; a child of it, a
  text console and a display already there do not).
- `autostart.rs` (Unix), in folders of the tests' own:
  `turning_it_on_writes_the_entry_and_off_removes_it`,
  `an_entry_the_desktop_made_shows_as_on_and_a_hidden_one_as_off`,
  `a_folder_that_cannot_be_written_says_what_failed_and_what_to_do`,
  `a_path_an_entry_cannot_hold_is_refused_with_what_to_do`,
  `the_config_folder_is_xdg_config_home_else_dot_config`,
  `a_program_replaced_while_it_runs_is_started_at_its_path`,
  `the_entry_names_vix_mix_as_the_packaged_entry_does_and_validates` (its `Name`, `Comment`,
  `Icon`, `StartupWMClass` are the packaged entry's, its file name the app id, and
  `desktop-file-validate` passes it where it is installed).
- What the tests cannot reach: a real login that comes too soon. The by-hand pass's step 13
  logs out and in at once, several times.
- `ctl.rs`: the words after `ctl` are one request to the mixer this build runs, an address
  alone a read and a `watch` one that goes on; `--fake`, `--socket <path>`, `-` and `--help`;
  what is not a request says what one is without asking a mixer (nothing, a flag alone, an
  unknown verb, a `set` without a value, a `raise` given an address); `raise` alone and with
  a token is a request; the usage names every verb but `unwatch` (`raise` among them) and
  every exit code.
- `tests/ctl.rs` (Unix), `vix-mix ctl --socket <path>` run as the program against a socket
  the test listens on, the control crate's service over the example console served on a
  thread: `a_request_prints_its_answer_and_exits_0` (a read, a write printing what it
  changed, a nudge the next run reads back, a write to what already is printing nothing,
  `raise` printing nothing);
  `a_refusal_is_on_standard_error_and_exits_1` (an unknown channel, the model's own
  refusal, a read-only address); `what_is_not_a_request_exits_2_without_asking_and_says_what_one_is`
  (with no mixer anywhere, and `--help` exits 0);
  `no_vix_mix_at_the_socket_exits_3_and_says_to_start_it`;
  `a_dash_relays_standard_input_and_ends_when_it_does` (the greeting, two answers, a blank
  line unanswered, a refusal on its `error:` line, exit 0 once standard input ended);
  `a_watch_prints_the_value_and_then_each_change_until_it_is_stopped` (two changes made by
  another connection, the command still running).
- `guard.rs`: `the_lock_is_one_for_the_session_whatever_the_profile_or_the_profiles_without_one`
  (under the runtime directory with no profile in its name; the profile's directory with no
  runtime directory or a blank one; none with neither);
  `a_held_lock_says_who_holds_it_and_a_line_half_written_is_not_read`;
  `the_launchers_token_is_carried_when_it_is_one_word`;
  `a_second_claim_is_refused_while_the_guard_lives_and_let_in_once_it_is_dropped` (on every
  platform); on Unix,
  `the_holder_writes_its_process_and_then_its_socket` (and the directory it makes is 0700);
  `a_second_holder_is_refused_while_the_first_lives_and_let_in_once_it_is_gone` (the
  test program run again as a child that takes the lock: while it lives a second claim is
  told it runs, with its process id; killed with no chance to clean up, its file left
  behind, the next claim takes the lock);
  `a_second_start_asks_the_first_to_come_forward_and_starts_nothing` (a lock and a real
  socket served on a thread: the `raise` reaches the service with the token, what is said
  names the holder; with the socket gone, what to do instead);
  `a_first_still_booting_is_waited_for_and_then_said_to_be_starting`.
- `tests/second_start.rs` (Unix), `vix-mix` run as the program with an emptied environment
  (a runtime and a configuration directory under the test's own, no display, no PipeWire)
  while the test holds the lock and serves the socket it names:
  `a_second_start_asks_the_running_mixer_forward_and_exits_0_having_started_nothing` (the
  `raise` arrives with `XDG_ACTIVATION_TOKEN`'s value, stderr says it, exit 0, and no event
  loop was asked for; with the socket gone, exit 0 and what to do; the lock let go, the start
  goes on towards a window and stops at "no event loop", exit 1).
- `meters.rs`: a level reads on the fader's taper; a peak holds 900 ms then falls 0.006 a
  frame to the level; the console's meters follow the host's frame by position.
- `meters_frame.rs`, on the `Harness`'s quiet frames (`Harness::quiet_frame`), each frame of
  the meters alone checked against a pass at the same state, primitive by primitive, clip
  rect and mesh exactly, through silence, levels across the travel, unity, clipping past the
  top, peaks held then falling, and half clipping, half silent:
  `a_frame_of_the_meters_alone_draws_what_a_pass_draws` (the example console, its fourteen
  faders found, nothing over a meter), `at_two_pixels_a_point_too`,
  `a_hot_fader_and_a_muted_one_draw_as_a_pass_draws_them` (the pointer over Master's fader,
  Music's muted Master send), `meters_stay_under_a_popover_over_them` (the plugin browser
  open over the strips beside Game, which lies over a meter, and the menu),
  `meters_stay_under_an_insert_dragged_over_them` (an insert held over Master's fader);
  `a_pass_tessellated_a_run_at_a_time_draws_the_triangles_egui_draws_whole` (every triangle
  in egui's order with its clip and texture, and the markers drawing nothing);
  `a_frame_with_input_or_new_numbers_is_a_pass` (an event, a new size, scale, focus or theme,
  a file hovered, any of the header's numbers, egui asking for a repaint, the first passes,
  a pass forgotten; only the time moving keeps it);
  `a_toast_or_an_open_search_field_asks_egui_for_repaints_so_every_frame_is_a_pass`;
  `a_fader_whose_record_is_not_its_paint_makes_every_frame_a_pass` (a record that differs
  from the paint, a marker lost, a fader more than painted; a lost marker draws the shapes
  whole, as egui would).
- `ui.rs`, headless frames of `ui::draw` that press nothing and ask nothing: the header names
  the app and shows the display, the DSP bar filled to the load with the peak's tick past the
  fill; the display says kHz without a needless decimal; headless frames of the display alone
  from a given `StatsFrame`: the DSP number reads tenths below 1 % and `0%` only for none,
  bright; the tick sits at the peak and, over the budget, pins at the bar's end while the
  number takes the mute colour (and passes 100 % when the average does), and a peak at or
  under 2 % draws none; with no rate the cell is a dash with no tick; the banner
  shows for no backend and not while the mixer runs (Idle and Disconnected are the
  acceptance's); the console draws the example's strips, inserts,
  readouts, scales and the add column; a muted send reads struck through and a bypassed insert
  faint; MON and MST light when the chain feeds that mix; previewing Master tags Monitor.
- `capture.rs`: read-back rows lose their padding; the PNG holds the pixels as drawn; an
  unwritable path says what to check.
- `gpu.rs`: a device from `device_descriptor`, after one upload the size of a frame's, has
  reserved megabytes of the card (12 MiB on the RTX 3090; under 32 MiB is the bound) where
  wgpu's default reserves 192 MiB; the test runs where there is a GPU adapter whose backend
  reports what its allocator reserved, and says so where it skips (CI's Linux leg has no GPU).
- `signals.rs` (Unix), in a process of its own because signals are the whole process's (the
  test program run again as its child): for each of `SIGTERM`, `SIGINT` and `SIGHUP`, a
  process that took the signals and never closes says which one asked and lives on, and a
  second one ends it as that signal does.
- `limits.rs` (Unix): the limit asked for from the session's 1024 is 65536, a lower hard
  limit is the ceiling, a limit already there is left alone, and wherever the hard limit
  allows it the result is at or above the 8192 a JUCE plugin would otherwise force; the test
  program itself ends with the limit asked for, its hard limit untouched, and a second call
  changes nothing.
- `tests/open_files.rs` (Linux), the binary itself (`CARGO_BIN_EXE_vix-mix`), started by a
  shell that first lowers its soft limit to 1024, as `vix-mix ctl -` against a socket the test
  greets it on: while it runs, `/proc/<pid>/limits` reads a soft limit of 65536 (or the hard
  limit where that is lower) and the hard limit the test itself has.
- `desktop.rs`: the desktop entry is found under the Wayland app id, its `StartupWMClass` is
  the X11 class, its icon is the app id, and it says `StartupNotify=true`;
  `a_window_asked_forward_restores_asks_for_focus_and_for_attention_until_it_has_it` (on a
  fake window: a minimised one restored, the focus asked for, attention asked for and let go
  of once at the first focus; one already focused asked for the focus and nothing more).

**By hand** (a GPU and a desktop, so not in CI):

- `cargo run -p vix-mix -- --fake --quit-after-frames 600` on Windows logs "drew 600 frames
  in 9.99 s after the first (60.0 a second)". With FIFO present the same machine drew 39 to 57
  frames a second, its acquire stalling up to 80 ms; mailbox holds 60.
- **CPU**, `--fake` at 60 frames a second on an RTX 3090 with 24 logical cores: the process's
  CPU time over 20 s after 4 s of warm-up, read per thread from PowerShell's `Get-Process`
  (all of it is the main thread's), debug and release run in turn four times each on the
  rebased branch. Of one core: 5.5 to 11.0 % in the debug build `cargo run` makes (6.4 the
  middle of the runs) and 3.8 to 6.3 % in a release build (4.9 the middle), on Vulkan; the
  branch's verifier measured 5.5 to 7.3 % and 4.4 to 5.2 % in the same way. Of the machine:
  0.16 to 0.46 %, the task manager's figure: the main session ruled handoff 05's "under 5 %
  CPU" per machine (the plan's intent being a window that is no CPU hog), so it is met. The
  figure moves with what else the machine runs, by more than the difference between the
  builds. A frame, timed in place in a debug build (release beside it): the console's drawing
  in egui's pass 0.38 ms (0.16), egui's own share of the pass 0.05 (0.04), tessellating the
  whole console 0.24 (0.2), encoding and upload 0.09, the surface's acquire 0.05, the driver's
  submit and present 0.45 (0.43, most of it CPU on the window's thread). An empty egui frame
  presented at 60 Hz costs 2.1 % of one core by itself. Tried and not kept: tessellating each
  icon's strokes once and reusing the mesh, moved into place or kept where it is drawn; side
  by side with the strokes tessellated every frame the frame's phases did not move (strokes
  this thin tessellate about as fast as a mesh is copied), so the icons stay as they are.
  Those figures predate the frame for the meters alone ([Two ways to draw a
  frame](#two-ways-to-draw-a-frame)); with it, the Windows figure is still to be taken. Minimised,
  0.00 %: no frame, the host served four times a second.
- **CPU with the frame for the meters alone**, on Inochi (Fedora KDE, the window on XWayland,
  an RTX 3090 on Vulkan presenting FIFO, a Ryzen 9 9900X with 24 logical cores), 2026-11-30,
  release builds of the commit before and of the change, run in turn three times each:
  `vix-mix --fake --quit-after-frames 1500` (a 1440 × 646 window, 60.0 frames a second in
  every run), the process's CPU time from 4 s to 24 s, summed over its threads from
  `/proc/<pid>/task/*/schedstat` (the clock ticks in `/proc/<pid>/stat` agree to within
  0.06), with `XDG_RUNTIME_DIR` set to a short directory of its own so the control socket
  opens without a toast. Of one core: 3.41, 3.65 and 3.44 % before; 1.93, 1.84 and 1.99 %
  after, 1479 of the 1500 frames of the meters alone in each (the rest the first passes and
  the passes after `FakeHost`'s DSP load moved, about once a second; the real host's moves
  four times a second, about four passes a second more). The target, under 5 % of one core
  in a release build, is met on Fedora before and after; the change halves it.
- **The fourth batch of round 1 on the mixer that plays**, on Inochi (Fedora KDE), checked by
  the user on 2026-11-30 before the merge (handoff 09 steps 8 to 11): the open-file limit kept
  with a JUCE plugin loaded, a second start from the launcher leaving one mixer, Start at
  login across logouts and logins at once, and a first start and a Rescan plugins with the
  machine's plugins, the window answering throughout.
- Minimised and restored (`ShowWindowAsync` from PowerShell, with the window's handle taken
  before it was minimised): no frame while minimised, drawing again at once when restored.
- `cargo run -p vix-mix -- --quit-after-frames 3` runs on the real host and exits 0.
- The control socket, on Fedora KDE with `--fake` (2026-11-16, a debug build, the installed
  mixer running beside it and untouched): the window opened
  `$XDG_RUNTIME_DIR/vix-mix/control-fake.sock`, mode 600 in a directory of mode 700, and
  removed it when it closed, the lock file staying. `vix-mix ctl --fake` read Mic's twelve
  values; toggled `/ch/mic/mute` (both sends); bypassed a plugin by name
  (`/ch/mic/fx/pro-c-2/enabled`); nudged Music's Monitor send by −3 dB; was refused an
  unknown channel with the six there are, exit 1; relayed two requests from standard input;
  exited 3 with no window running; a request took 2 ms. `vix-mix ctl --fake watch
  /ch/mic/mute` printed each of two toggles made half a second apart by another run of the
  command, and nothing for two made within one frame, which left the value where it was.
  The window kept its 60 frames a second throughout. Not run: the real host (a debug build
  would have been a second mixer, issue 34; it is now refused by the lock), so not a hidden or
  an idle window woken by a request, and no sound.
- Devices over the control socket, the same day and way: `get /out` listed the example's
  four outputs; Monitor was switched to the speakers by description
  (`set /mix/monitor/device/name Built-in speakers`) and to the HDMI output by node name,
  and a `watch` in a second terminal printed both; Mic's input was switched; Master took
  `none`; Monitor's `none` was the model's refusal, an unknown device listed the four there
  are, and an app channel was told it has no input, each exit 1. Not run: a real device,
  so not the graph PipeWire is given when a mix changes its output, and not a device
  pulled out.
- A signal, on Fedora KDE with `--fake` (2026-11-11): `kill -TERM` on the window running on
  X11 and `kill -INT` on it running on Wayland each logged "SIGTERM (SIGINT) asked Vix Mix to
  close" and ended the process with 0. Not run: a signal with the real host and apps routed
  (handoff 09 item 10).
- The window's names, the same day and machine with `--fake`: on X11 `xprop` read the
  window's `WM_CLASS` as `"vix-mix", "vix-mix"` and, started with `DESKTOP_STARTUP_ID` set,
  its `_NET_STARTUP_ID` as that token; with no X display KWin read the window's app id as
  `org.chimaeraproject.vixmix` and its desktop entry as the same. Not run: the launch
  feedback itself (handoff 09 item 9).
- `raise` on Fedora KDE with `--fake` (2026-11-30, a debug build, the installed mixer running
  beside it and untouched): `vix-mix ctl --fake raise` to a window two seconds old exited 0
  and the window kept drawing at 60 frames a second. What the desktop did with the request
  was not looked at (the window was new and in front), and the lock and a second start were
  not run outside the tests, since the real host is the one that takes it.
- The capture command above writes the 1800 × 976 PNG, byte for byte the look gate's (again
  on the branch rebased onto lane 06's host, and at master before the DSP peak tick on
  2026-11-10, on the RTX 3090 under Vulkan; the reference was then retaken, § The capture).
- An editor: a scratch profile (`CHIMAERA_CONFIG_DIR`) with Goodhertz's Tone Control 3 on Mic
  opened it in a window titled "Ghz Tone Control 3 · Mic · slot 1" at the 552 × 404 it asked
  for, drawn by the plugin, and closed it through the host when its window closed (again
  after the windows moved behind `Opener` and `EditorWindow`: client area 552 × 404, "closed
  the editor of Ghz Tone Control 3 · Mic · slot 1" on the window's close message).
- The look itself was the user's verdict on the PNG beside the screenshot, not a pixel diff.
