# Host (`vixmix-host`)
**Owns:** `crates/vixmix-host/`

**Reference — the contract as [handoff 06](../handoffs/06-host-and-integration.md) built it on
2026-11-04.** `vixmix-host` is the orchestrator: one `Host` owns the setup, the engine, the
plugin instances and the backend, and is the only thing the window talks to. `RealHost` wires
them in the order this page sets out (boot, routing, acting on each command's `Applied`, the
debounced autosave, the instances' lifecycle, shutdown); `FakeHost` serves prototype v5's
example data with simulated meters and no audio, for the window's tests and the look gate.
Every `Host` method runs on the UI thread; the host reaches the tick only through
`Engine::prepare`, `reap`, `set_rate` and `set_up_again` and the meters, stats, DSP counters
and problems it reads. It draws nothing and owns no window: the app hands it raw window
handles for editors.

## What it owns and what the others keep

| The host | The others |
|---|---|
| boot and shutdown order, acting on `Applied`, the debounced save, moving an unreadable file aside | the model: what a command means and what it changed ([model.md](model.md)) |
| choosing the backend, deriving its graph from the setup, routing every app as it appears, the state the banner shows | the backend: the streams, the rings, the routing writes ([pipewire.md](pipewire.md)); the engine: the tick ([engine.md](engine.md)) |
| when instances are made, kept for an undo and retired; capturing their state before a save | the plugins crate: how ([plugins.md](plugins.md)) |
| when to scan, what a scan's end does (the catalog swapped, inserts tried again, `plugins.ron` written), how often the window hears of it, the favourites and recent it keeps in `plugins.ron` | the plugins crate: the scan, its thread and its cache |
| `FakeHost`, the window's fixture | the window: drawing all of it ([app.md](app.md)) |

## The trait

```rust
pub trait Host {
    fn setup(&self) -> &Setup;
    fn apply(&mut self, cmd: Command) -> Result<Applied, Refused>;
    fn poll(&mut self) -> Vec<HostEvent>;
    fn meters(&self) -> MeterFrame;
    fn stats(&self) -> StatsFrame;
    fn catalog(&self) -> &Catalog;
    fn apps(&self) -> &[AppPresence];
    fn devices(&self) -> &[DeviceInfo];
    fn open_editor(&mut self, instance: InstanceId, parent: RawWindowHandle) -> Result<EditorSize, HostError>;
    fn tick_editors(&mut self) -> Vec<(InstanceId, EditorEvent)>;
    fn resize_editor(&mut self, instance: InstanceId, size: EditorSize);
    fn close_editor(&mut self, instance: InstanceId);
    fn save_now(&mut self);
    fn problems(&self) -> &[InsertProblem];
    fn set_favorite(&mut self, plugin_id: &str, favorite: bool);
    fn rescan_plugins(&mut self);
    fn failed_plugins(&self) -> &[FailedBundle] { &[] }
    fn next_poll(&self) -> Option<Duration>;
}
```

`HostEvent`: `SetupChanged`, `Toast(String)` (a message that says what to do: an unreadable
file, a plugin that cannot be made, a state that did not load, scan failures, Monitor's device
gone), `Apps`, `Devices`, `Backend(BackendState)` (the first poll always reports it),
`PluginScan(ScanProgress)` (a plugin scan is describing bundles: `done`, `total` and the bundle
`describing` now, the plugins crate's type, re-exported; at most every `SCAN_PROGRESS_EVERY`,
100 ms, and only once the scan describes a bundle, so a start that reuses its whole record says
nothing until it ends), `PluginsRescanned` (a scan ended, the start's or a rescan, and always
after its last `PluginScan`: the catalog and `failed_plugins()` are new),
`EditorClosed(InstanceId)`, `Problems(Vec<InsertProblem>)` (the inserts
playing as pass-throughs changed; `problems()` lists them, each with its strip, instance,
plugin id and a message that ends with the fix), and `Removed { message, undo }`: a channel or
an insert was removed, the window shows `message` ("Removed channel Music", "Removed Pro-Q 3
from Mic") with an Undo for `UNDO_TOAST` (5 s), and Undo applies `undo`, a `RestoreChannel` or
`RestoreInsert` ([model.md](model.md) § Commands) that puts it back as it was, plugin state
included. `InsertProblem` is the engine's, re-exported.

`BackendState`: `Absent { reason }` (no backend; the null backend runs the engine, silent),
`Simulated` (`FakeHost`), `Connecting`, `Running { rate, quantum }`, `Idle { reason }`
(connected, but nothing drives the mixer) and `Disconnected` (the daemon went away; the
backend reconnects). `banner()` is the reason of `Absent` and `Idle`, and `DISCONNECTED` for
`Disconnected`; `NO_BACKEND` is exactly "No audio backend on this platform". `live()` (meters
move, which sets the window's 60 Hz repaint) is `Simulated` or `Running`. `MeterFrame
{ channels: [ChannelLevels; 8], monitor, master }` holds linear peaks (`Stereo { left, right
}`) by channel position, copied once per frame; `StatsFrame { rate, quantum, dsp_load,
dsp_peak, xruns }` with `quantum_ms()`: `dsp_load` is the load over the last quarter second
(the busy time over the audio it made, every cycle counted), `dsp_peak` the worst single
cycle's load in about the last second, held, both fractions of the budget and neither clamped,
so an overload above 1 stays visible (§ Every poll). `AppPresence { app, running }`.
`tick_editors` pairs each event with its instance, because the window keeps one editor window
per instance. `resize_editor` tells an open editor its window now has `size`
(`EditorSession::resize`: the kit's resize is asynchronous, so a plugin knows the size its
window took only once told; change request 10): an instance with no open editor is ignored,
and a size the plugin refuses is logged rather than a toast, because a window can report many
sizes in a row.

`next_poll` is how long the window may wait before it polls again although nothing happened on
its side: `None` when the host waits for nothing. `set_favorite` stars a plugin and keeps it;
`rescan_plugins` is the menu's Rescan plugins, which starts a scan beside the window and
returns at once (§ The plugin scan). `failed_plugins()` lists the bundles the last scan could
not describe (`FailedBundle { path, name, reason }`, the plugins crate's, re-exported: the
reason without the path, ending with what to do), for the browser to show as failed; it has a
default (none), so a `Host` of a test need not name it (change request 17).

## `RealHost`

`RealHost::boot(BootOptions { config_dir, debug_build, audio, plugin_dirs, plugin_scan })`. The directory
is `config_dir` or `persist::profile(debug_build)` (`HostError::NoConfigDir` when the platform
names none). `audio` is an `AudioBackend`: `Null` (the default, so a test never touches a
desktop's audio) or `System { app_name }` (`AudioBackend::APP` is `vix-mix`, what the app
asks for; a test against the headless daemon names its own). `plugin_dirs` is `None` for the
SDK's standard places and the preferences' extra directories, or `Some` for only these.
`plugin_scan` is how the scan describes a bundle it must load, the plugins crate's `Describe`
(re-exported with `ScanCommand`): `InProcess`, the default and a test's, or
`InChild(ScanCommand)`, what the app asks for, its own executable with `--scan-bundle`, so a
plugin that crashes while it loads is that bundle's failure and Vix Mix runs on
([plugins.md](plugins.md) § Loading a bundle in a child process). `answer_scan(bundle)` is the
child's side, what `vix-mix --scan-bundle` runs: the plugins crate's `answer_scan` under the
name Vix Mix gives itself to plugins ("Vix Mix", in either process).

### Boot

In this order:

1. `setup.ron` and `plugins.ron` are read (an unreadable file is a toast and the default; an
   unreadable `setup.ron` is moved aside at the first save), and the scan's record
   (`ScanCache::load`), whose failed bundles are `failed_plugins()` from the start.
2. A plugin scan starts beside the window (§ The plugin scan) and boot goes on without waiting
   for it: the catalog is the one `plugins.ron` kept until the scan ends.
3. The engine is made (48 kHz until the backend says, `MAX_QUANTUM`), the rack and the
   instances; `Instances::sync` makes every insert's instance with its stored state from that
   catalog, so a setup whose plugins are all in it sounds from the first cycle as before. An
   insert that cannot be made passes audio through (Vix's rule) and, while the scan runs, is
   not called missing: its slot says the scan under way may find it, and it is said once,
   when the scan has ended without it. The engine is prepared, so it has a graph before any
   tick asks.
4. The backend starts with the setup's graph. On Linux with `System`, `vixmix_pipewire::Backend`
   is connected as `app_name`, asking for the setup's quantum, and kept for the whole run; if
   PipeWire refuses, the null backend runs with "No audio backend: " and the refusal, and
   PipeWire is asked again every 5 seconds. On any other platform `System` is the null backend
   with `NO_BACKEND`; `Null` says "Started without an audio backend: the mixer runs silent".

Booting writes nothing; the scan's end writes `plugins.ron`, and that only when it learned
something.

### The plugin scan

A start and the menu's Rescan plugins scan the same way, beside the window: the plugins
crate's `PluginScan` over the folders (`plugin_dirs`, else the standard places and the
preferences' extras, taken when the scan starts) against the record (a rescan's with its
failures forgotten, so each is tried again), describing as `plugin_scan` says. With the app's
`InChild` the walk and every child wait on the scan's own thread, which runs no plugin code;
with `InProcess` the scan runs on this thread a bundle a poll, since a plugin's module is
loaded only on the UI thread ([plugins.md](plugins.md) § The scan beside the window). The
instances hold for it (`Instances::hold_for_scan`): an insert that cannot be made waits, its
`problems()` message is "<name> is not in the plugin list yet: the plugin scan under way may
find it…", and nothing calls it missing.

Each poll looks at the scan (§ Every poll). While it describes a bundle the window is told how
far it is (`PluginScan`, at most every 100 ms), and `next_poll` is at most 100 ms, so a hidden
window still hears its end. At its end: the scan's numbers are logged; its failures make one
toast that names the first two and counts the rest (a start says a failure it kept again, as
before); the stars and recent picks made while it ran are kept over the scan's; `plugins.ron`
is written when it described something, a bundle went, or it was a rescan; the catalog, the
record and `failed_plugins()` are the new ones; every insert that failed is tried again
(`retry_failed`), so one the scan found is made and plays, and one it did not is said now,
once; the engine is prepared; and `PluginsRescanned` is reported, after every `PluginScan`.

While a scan runs: Rescan plugins during a start's scan (which keeps failures) runs once that
one ends, however often it was asked; during a rescan it is that rescan, and nothing more
runs. A plugin folder changed in Preferences leaves the running scan alone: it walks the
folders it started with, and the next scan (Rescan plugins, or the next start) walks the new
ones, as when no scan runs. A quit stops it (§ Shutdown). `finish_plugin_scan()` waits for the
running scan (and one asked while it ran) and takes in its end as a poll would, for a test or a
tool; `scanning()` says whether one runs. The window never waits.

### Acting on a command

`apply(cmd)` runs the model's `apply` and then acts on `Applied`, part by part:

- **Before**, a command that removes or copies inserts (`RemoveChannel`, `RemoveInsert`,
  `MoveInsert` with `copy`) takes each live instance's current state into the setup, so the
  undo and the copy carry the plugin as it sounds now; this is worked out on a copy of the
  setup, so a refused command changes nothing.
- **`removed`**: the instances stay live, kept for the undo for `UNDO_TOAST` and a second (at
  most 64 kept; past that the oldest is let go early, and its undo makes it again from the state
  it was removed with); their editors close (`EditorClosed`); `Removed { message, undo }` is
  reported. Once the time is up the next poll retires them.
- **`created`**: an instance kept for an undo is simply named again (the engine takes it back,
  runtime state and all); anything else is made by `Instances::sync` with its stored state.
  `AddInsert` also puts the plugin at the front of the catalog's recent list and keeps it.
- **`engine`** (or any instance made or retired): the snapshot is prepared.
- **`graph`**: the backend's graph is applied — the channels in order (an app sink, or a
  capture on its device), Monitor's and Master's devices, the Master source always published.
  A new quantum is asked for in place first (`Backend::set_quantum`, change request 9): no
  node is made again, so every app stays in its channel and every link stays (a recorder's of
  the Master source, one made by hand); a larger quantum costs one short gap while the
  backend's rings grow (measured at 256 to 512: one gap of 1024 frames on the Master
  source).
- **`graph` or `routing`**: every app playing now whose sink changed is routed again, after
  the graph (a routing names a sink of the newest graph). A rename changes the channel's sink
  name, so its apps are routed to the new name (the backend also moves them itself); a removed
  channel's apps go home to the default; a restored channel's apps come back to it.
- **`save`**: `SetupChanged`, and the autosave is due 500 ms after the last change, never more
  than 5 s after the first unsaved one.

### Routing

On PipeWire, every app stream is routed **the moment it appears** (`AppStreamAdded`): to the
`node.name` of the channel whose source names it (`AppRef::matches`: portal app id, else
binary, else name, a launcher's app id and a runtime's binary such as Wine's counting as none; `<app>.ch<id>.<slug>`), or home to the default with `route(node, None)`.
This is the apply-on-appear rule: WirePlumber restores routings it remembers, unreliably, so
the host's rule is the routing of record. The host remembers its newest routing per app
stream and routes again only when it changes. After a reconnect the backend reports every app
again and each is routed again. At most 128 devices and 256 app streams are followed.

### Every poll

`poll()` pumps the null backend one quantum (256 frames), or handles PipeWire's events (at most
1024 a poll): `Connected { rate }` calls `Engine::set_rate`, `TickSource` and `QuantumChanged`
update the state, Master out or the Master source driving the tick while the device the setup
names for Monitor is not among the devices the backend reports is a toast, said once for that
device until Monitor plays again (not at each reconnect while it stays away, and never on a
first start before Monitor's device is picked): "Monitor's output device is not there…" when
Master out plays, or, when no mix plays to a device, "Monitor's output device “Headphones” is
not there and no mix plays to a device: the mixer waits for it…", which names the device, says
the mixer runs only while an app records “Vix Mix Master” until then, and says to plug it in or
pick another output for Monitor. Monitor's stream refused while the backend reports its device
says neither: both say the device is not there, and the backend connects that stream again each
second while the device is there, so the tick can move back and forth each second; nor does that
device unplugged afterwards while the tick stays where it is (only a tick that moves says the
toast; an idle banner names the device); devices and app streams update `devices()` and
`apps()`, and each app that appeared is routed.
Then the DSP load window (`load.rs`, `LoadWindow`) takes the engine's counters
(`LoadReading::take`: `Stats::frames` and `rate`, `DspCounters::busy_ns`, and the worst cycle
with `take_peak`) and the poll's time; it keeps no clock of its own. Once a window of 250 ms
has run, the load is the busy time it moved over the budget of the frames it moved (frames ÷
rate), so a plugin that makes cheap and expensive cycles in turn (issue 25: 480-frame blocks
fed 256 at a time) reads its average, not whichever cycle was last; a cycle still running at a
reading lands in the next window, and one that ends between the reading's two loads may put its
frames in one window and its busy time in the next (at most a quarter of a point for the
issue's cycle, taken back by the next window). The window's worst cycle takes the peak when it
is as high, or once the peak has been held 1 s, so the peak falls to the newest window's. A
window in which no frame ran (the engine idle) reads zero and the peak falls after its hold; a
new rate, or counters that went back, begin the window again with what shows kept until it
ends; no rate, or no frames, divides by nothing.
Then the plugin scan is looked at: its end is taken in (§ The plugin scan), or, while it
describes a bundle and 100 ms have passed since the window was last told, how far it is is
reported as `PluginScan`.
Then `Engine::reap` and `Instances::reap`; `Instances::tick` (an editor's edit goes to its
processor and makes the autosave due; a dirty plugin is `SetupChanged` and due;
`IoChanged(instance)` calls `Engine::set_up_again(instance)`); the instances kept for an undo
whose time is up are retired; the engine is prepared again if the rack's generation moved past
the running graph's; the instances' notices become toasts; `Engine::problems()` is compared
and reported as `Problems` when it changed; the backend's state is reported when it changed;
the save runs when due.

**The state on PipeWire**: `Disconnected` while the daemon is gone; `Connecting` until the
backend says which output drives the tick; `Idle` with "The mixer is stopped…" when nothing
can (`TickSource::Stopped`), or with "No mix plays to a device, so the mixer runs only while an
app records “Vix Mix Master”…" when only the Master source could and the engine has not run a
cycle for 250 ms; `Running { rate, quantum }` once the tick has run. While the device the setup
names for Monitor is not among the devices the backend reports, both `Idle` banners name it
instead and say the mixer waits for it: with nothing driving it, "The mixer is stopped:
Monitor's output device “Headphones” is not there and no other output runs…" (`Stopped` comes
so when the Master source's stream was given up on too, and for a moment at each connection
before the streams are made); with only the Master source, the words of its toast above. The
name follows each tick source, device and setup change (another device picked for Monitor is
the one named while it is not there: the backend says nothing new when the tick stays where it
is) and goes once Monitor plays; a device the backend reports is never called missing.

`apps()` lists every app playing now, then every app a channel names that is not playing,
then every other app seen since start (the newest 64), each once. `stats()` is the engine's
rate, the last cycle's quantum and the xruns the backend counted, with the load window's
average and held peak as `dsp_load` and `dsp_peak`.

`next_poll()` on `RealHost` is the earliest of: the autosave's due time, the first kept
instance's end, 100 ms while a plugin scan runs, 50 ms while an editor is open or an instance is still retiring, 50 ms while
PipeWire is kept (its news comes by itself), and the next ask on Linux when PipeWire refused.
On the null backend with nothing pending it is `None`, so the window can idle.

### Saving

`save_now` takes every live instance's state into the setup (`SetInsertState`), creates the
directory, moves an unreadable `setup.ron` aside to `setup.ron.unreadable` rather than saving
over it, and writes atomically (`persist::save`). A failure is a toast; the next change tries
again.

### Shutdown

Dropping `RealHost` shuts down in this order: a plugin scan still running stops first
(`PluginScan::stop`: its thread sees the flag within a few milliseconds and kills the child it
waits for with its process group, so a quit waits out no plugin's timeout and leaves no child
behind), and what it described is kept in `plugins.ron` with the old record of every bundle it
did not reach, so the next start goes on from there (the bundle it was describing is described
again then); every editor closes (before its window and its instance go); every app the host routed to a channel is routed home and the backend leaves
(`Backend::disconnect` writes those routings and waits for the daemon's roundtrip first, change
request 8), so no tick runs again; the final save, if anything changed, while every plugin is
still live to give its state; an empty graph is prepared, so every lent instance comes home on
this thread; then every instance is retired and reaped here, processor before controller (the
kit's [vst3-host.md](https://github.com/thechimaeraproject/chimaeraproject-kit/blob/master/handbook/reference/vst3-host.md)
§ Lending). The app drops the host before its window, and does so when its window is closed
and when `SIGTERM`, `SIGINT` or `SIGHUP` asks ([app.md](app.md) § The shell); a process ended
any other way (`SIGKILL`, a crash) runs none of this.

For tests, `config_dir()`, `backend()`, `engine()`, `is_live(instance)`, `scanning()`,
`finish_plugin_scan()` and
`null_input(index)` (the null backend's input for a channel, which every later poll plays)
read and feed it from outside, and `set_param(instance, param, value)` moves a plugin's
parameter as the mixer's own control would (`Instances::set_param`: the controller shows it,
the processor plays it from its next block, and the autosave comes due), which is how a test
changes a plugin's state while it plays.

## `FakeHost`

`FakeHost::new()` (or `with_seed`) serves `vixmix_model::example::setup()`, the example's 13
apps with their running flags, its 4 inputs and 4 outputs, and its 42-plugin catalog with
favourites and recent. Its meters are the prototype's `tick`: each channel chases a level its
style's `target` picks every 110–490 ms (speech, game, steady, low, burst), easing 0.22 a frame
with jitter; a channel whose apps are none of them running is silent; a send scales the level by
its fader's linear gain, a muted send reads zero, and each mix reads the loudest unmuted send
into it times its own level (Monitor reads the Master sum while previewing). The randomness is a
seeded xorshift, so a seed gives the same signal every run; `advance(ms)` steps it a 60 Hz
frame at a time and `poll` advances to the wall clock. DSP load reads 6–9 %, as the
prototype's, and its peak three points above it, so the header shows its peak tick. It hands
out the same `Removed { message, undo }` as `RealHost`, stars plugins in its catalog, has no
problems, and lists no failed bundle until its first rescan. Its rescan walks a simulated scan
on its own clock: `FAKE_SCAN`'s six bundles, one every `FAKE_BUNDLE_MS` (450 ms), each told as
`PluginScan` when it is reached, then `PluginsRescanned` with the last, "Old Tape Echo.vst3",
failed (a crash, in a real scan's words); asked again while it runs, it is that scan. So
`--fake` shows the progress and the browser's failed row by hand, a test steps it with
`advance`, and the look gate's capture, which never rescans, is unchanged. `next_poll` is
`None` (its meters are live, so the window draws at its frame rate). It never writes a file,
`open_editor` answers `HostError::Simulated`, and `resize_editor` does nothing.

## Verification

`cargo test -p vixmix-host` (with the test plugin built: `cargo test --workspace` builds it):

- **Unit tests.** `real`: it boots on the null backend and says so first, pumps a quantum a
  poll and writes nothing when nothing changed
  (`it_boots_on_the_null_backend_and_says_so_first`); a size for an instance with no open
  editor is ignored; `System` on a platform without a backend
  is the null backend with `NO_BACKEND`; a change is saved once the setup has been quiet and
  restored at the next boot; quitting with a change pending saves it; an unreadable setup is
  kept aside; a removed channel comes back through the undo the host hands out, and a refused
  command changes nothing; a missing plugin is said once and listed as a problem; scan failures
  make one toast; once booted, its DSP load and peak read zero until a load window has run,
  then the null backend's, the peak at least the load. `load`, on the engine's own counters
  written from made-up cycle times at made-up instants, polled at 60 Hz (no wall clock):
  nothing shows until a window has run; an idle engine reads zero and its peak falls once
  held; a new rate begins the window again and no window mixes the two rates; counters that
  do not move, no rate and counters that went back read zero; a late window and a late cycle
  read above 1; and a 480-frame plugin fed 256-frame blocks, whose last cycle toggles between
  under 1 % and about 12 %, reads its average to within half a point in every window, with
  the expensive cycle as its peak
  (`a_480_frame_plugin_fed_256_frame_blocks_reads_its_average_and_its_worst_cycle`).
  `autosave`: 500 ms of quiet, never longer than 5 s. `apps`: playing first,
  then the setup's, then those seen before, each once, and the seen list bounded. `undo`: a
  removal's undo puts back exactly what it took. `audio::linux` (Linux, no daemon): the graph
  is the setup's channels in order with the Master source; an app goes to its channel's sink,
  follows a rename, and goes home when its channel is removed; the state follows what the
  backend says (connecting, idle while only an unrecorded Master source could drive the mixer,
  running at the quantum it reports, nothing said when Master out ticks before Monitor has a
  device, disconnected until the daemon is back, idle when nothing drives it); Monitor's device
  gone is said once when the setup names it, in Master out's words or the Master source's, not
  again at a reconnect while it stays away, again once Monitor played and lost it again, and
  not when Monitor's stream is refused while the backend reports its device
  (`monitor_gone_is_said_once_when_the_device_the_setup_names_is_not_there`); the idle banner
  names Monitor's missing device, stopped or with only the Master source, until Monitor plays,
  never names one the backend reports, and follows Monitor's device unplugged or plugged back
  while the tick stays where it is and another device picked for Monitor
  (`the_idle_banner_names_monitors_device_while_the_mixer_waits_for_it`); every app is
  routed the moment it appears, to its channel or home, follows a rename and is forgotten when
  it goes. `fake`: the first poll reports a simulated
  backend with the example's apps and devices; meters move, a muted send and a muted mix read
  zero, the same seed gives the same frames; previewing shows the Master sum on Monitor; a
  removal hands out the undo that puts it back; the DSP load reads 6 to 9 % with its peak
  three points above; a rescan walks the simulated scan in order, is not started twice, ends
  with `PluginsRescanned` and lists one failed bundle
  (`a_rescan_walks_a_simulated_scan_in_order_and_ends_with_one_failure`).
- **`tests/null_backend.rs`**, every platform, with `vixmix-plugins`' test plugin
  (`tests/common/mod.rs` lays it out as an installed bundle): a constant through the test
  plugin at gain 0.25 on a channel with MON on and MST off reads 0.2 on the Monitor send and mix
  and 0.8 dry on Master, and a save and a reload give the same setup (the captured state is the
  one loaded) and the same frame
  (`the_test_plugin_plays_through_a_channel_chain_and_comes_back_after_a_reload`); a removed
  insert's instance stays live while its toast shows, comes back playing on undo, is retired
  once the toast has run out (the test sleeps as `next_poll` lets it) and is made again from
  its state by a late undo
  (`a_removed_insert_keeps_its_instance_until_its_undo_toast_dies`); a copy on the Master mix
  sounds like its original (`a_copied_insert_sounds_like_its_original`); the plugin moved while
  it plays (`set_param`) is heard from the next block, is on disk once the debounce has run out
  with the state taken from the live plugin, moved again and quit at once is kept by the quit's
  save, and sounds so after a relaunch
  (`a_plugin_moved_while_it_plays_is_saved_with_its_new_state_and_sounds_so_after_a_relaunch`).
- **`tests/scan_child.rs`**, every platform: `BootOptions::plugin_scan` reaches the scan. With
  a child command that cannot start, the test plugin (which must be loaded) is a toast naming
  it and the command and the catalog is empty; the next boot, with `vixmix-plugins`' test child
  (`examples/scan_bundle.rs`), loads it there and finds it
  (`the_boot_options_scan_loads_each_plugin_in_the_child_it_names`). The scan beside the
  window, with `vixmix-plugins`' plugin that never finishes loading (`test_hang`) installed
  beside a cached test plugin and the app's one-minute timeout: boot returns within seconds
  with the scan running, the setup's insert made from the cached catalog and nothing passing
  through, `next_poll` 100 ms; every poll answers within a second and the host tells
  `PluginScan { done: 0, total: 2, describing: "A Hang.vst3" }`; dropping the host takes under
  five seconds and, on Linux, leaves no process with the bundle in its command line
  (`the_host_boots_and_answers_while_a_plugin_hangs_in_its_scan_and_quits_without_waiting_for_it`).
  On a first start whose setup names the test plugin and one this machine lacks, both slots
  say the scan under way may find them; when it ends, the test plugin is made and was never
  called missing, the other is said once, progress came first and the end last
  (`an_insert_the_scan_finds_plays_without_being_called_missing_and_one_it_does_not_is_once`).
  A bundle that cannot be read is listed by `failed_plugins()` with its name and reason, kept
  across a start, and after it is fixed a Rescan plugins, which returns with the scan
  running, lists it no more
  (`a_failed_bundle_is_listed_with_why_and_comes_back_after_a_rescan_that_succeeds`). Rescan
  plugins asked twice during a start's scan runs once after it (two ends in all), asked again
  during a rescan is that rescan (one end), and a plugin folder added in Preferences during a
  scan leaves it running to its single end
  (`a_rescan_asked_while_a_scan_runs_follows_a_starts_and_is_a_running_rescan`).
- **`tests/headless.rs`**, Linux, against the daemon of `scripts/ci/headless-pipewire.sh`
  ([Run a headless PipeWire](../cookbook/run-headless-pipewire.md); without its marker each test
  says how to start it and passes, under `CI` it fails), one test at a time, under
  `assert_no_alloc`'s allocator:
  `an_app_plays_through_its_channel_to_monitor_and_master_and_comes_back_after_a_relaunch` —
  the host boots on the daemon with a setup naming a player, the test plugin at half gain and
  Monitor on the null sink, and runs at 48 kHz and 256; a `pw-play` sine is listed as playing,
  routed into Music's sink and read through the plugin on Music's meter; the null sink and
  `pw-record` of the Master source both hear it at the plugin's level; the plugin is moved
  while it plays (`set_param`) and Music follows; quitting at once clears the player's routing,
  it goes back to the default, and the quit's save takes the plugin's new state; the relaunch
  gives the same setup with that state and the player back in Music, sounding as moved. It
  waits a second before that relaunch, for CI's PipeWire (the next test).
  `a_mixer_started_again_at_once_takes_the_playing_app_back_into_its_channel`, on request
  (`cargo test -p vixmix-host --test headless -- --ignored a_mixer_started_again`) because it
  holds only on a current PipeWire — twenty times over, the host quits and boots again with
  nothing in between while the player plays, and each new host has the player back in Music
  and heard. It passes on PipeWire as Fedora 44 ships it and fails on PipeWire as Ubuntu 24.04
  ships it, which CI runs, where a stream routed back within 20 ms of the quit is left linked
  and silent ([handoff 09](../handoffs/09-round-1-fixes.md) item 3 has the measurements, and
  why the quit does not wait for the apps it sent home).
  `a_new_quantum_keeps_the_app_in_its_channel_and_the_master_source_recording` — with the
  player in Music, a link made by hand into Music's sink and `pw-record` on the Master source,
  `SetPrefs` asks for 512: the host runs at 512, every node of ours keeps its `object.serial`
  (none made again), three seconds later the player is still in Music and heard there, the
  hand-made link stands, and the recording carries the mix throughout but for one gap of at
  most two cycles at 512 (measured: 1024 frames, every run).
- **`tests/refused.rs`**, Linux, alone in its binary because it changes the environment:
  `a_pipewire_that_refuses_is_the_null_backend_with_its_reason_and_is_asked_again` — with
  `PIPEWIRE_REMOTE` naming a socket that does not exist, `System` boots on the null backend with
  "No audio backend: PipeWire refused to connect to the daemon…" and the check it names, polls
  pump it, and `next_poll` is at most 5 s; with the variable put back, the next ask (not before
  5 s) takes PipeWire.

The by-hand pass on real hardware is [the cookbook](../cookbook/by-hand-pass.md).
