# 09 — Round 1 fixes

**Record — in progress: the first pass ran on 2026-11-10 (handoff 08 step 4) and wrote the
Goal; its fixes are steps 5 and 6, step 7 fixes what daily use found on 2026-11-13, and the
steps from 8 to 12 (2026-11-30) fix what was read from the machine since and the items this
round still held, each as it lands; step 13 (2026-12-15) fixes what daily use found after.** The pass was hours of daily use on Inochi (Fedora KDE, the
RPM built from commit `6c8bb3e`), not the cookbook step by step. This handoff also holds what
the earlier lanes left open for it, each numbered under [Open going in](#open-going-in) with
where it lives and what to check: one that held or was fixed is struck through with the date,
and the rest stay open, each under its issue. **Needs:** 08 (its step 4 is this handoff's first
step), 05. **Runs alongside:** 07. **Size:** set by the pass.

## Goal

What the first by-hand pass on the real machine found, fixed. The section is filled the way
Vix's
[handoff 22](https://github.com/thechimaeraproject/Vix/blob/master/docs/handoffs/22-round-1-fixes.md)
was filled: for each failure, what you did, what you saw and what you expected; then the steps
fix them, each in the crate that owns it. The pass of 2026-11-10 ran as use rather than in the
order of [the by-hand pass](../cookbook/by-hand-pass.md), so its two findings are in the order
they were met:

1. **A plugin that aborts while its module loads takes the scan, and Vix Mix, down with it**
   ([#26](https://github.com/thechimaeraproject/vix-mix/issues/26)). Did: Rescan plugins with
   Windows plugins bridged by yabridge, one of which (Softube's Saturation Knob) could not reach
   its licence service and returned no factory. Saw: yabridge's Linux side called
   `std::terminate` inside the module's entry, the process aborted, and the bundles after it
   were never reached. Expected: that bundle marked failed, the others scanned, Vix Mix still
   running. Step 5.
2. **The DSP readout flickers between about 12 % and 0 %**
   ([#25](https://github.com/thechimaeraproject/vix-mix/issues/25)). Did: one native plugin on a
   channel at a quantum of 256. Saw: the header's DSP figure alternating between about 12 % and
   0 %. Expected: a steady figure that still shows the expensive cycles. Step 6.

Daily use after the pass found a third, on 2026-11-13:

3. **The window holds 64 MiB of an NVIDIA card's 256 MiB CPU-visible window (BAR1)**
   ([#37](https://github.com/thechimaeraproject/vix-mix/issues/37)). Did: left Vix Mix running, as it always is because all audio goes through it, on
   an RTX 3090 without Resizable BAR, through a VR session. Saw: the window filled, the driver
   refused the next mappings (`NVRM: dmaAllocMapping_GM107: can't alloc VA space for mapping`),
   KWin's among them, and the desktop froze until a power-off. Vix Mix did not fill it alone (a
   Chromium-based app's burst went over the top), but it was the largest steady holder: one
   64 MiB mapping kept for its whole run, of about 97 MiB used on the idle desktop. Expected: a
   window that draws a few thousand vertices a frame to hold a few megabytes. Step 7.

Four more were read from the machine since, three on 2026-11-11 from the journal and the
core dumps of the same days' use on Inochi, and the fourth on 2026-11-21. Each names its
step where it has one:

4. **A bridged plugin that throws on the audio thread aborts Vix Mix**
   ([chimaeraproject-kit#219](https://github.com/thechimaeraproject/chimaeraproject-kit/issues/219)).
   Did: hours of use with a Windows plugin bridged by yabridge on a channel. Saw: Vix Mix gone,
   twice on 2026-11-10 (03:30 and 21:40), the journal's last words "panic in a function that
   cannot unwind"; the core dump of the second holds the `std::system_error` ("read: Connection
   reset by peer") the bridge threw out of `process` when its Wine host went, which unwound
   into PipeWire's `process` callback. Expected: the plugin fails as a plugin and the mixer
   plays on. The kit's `vst3-host` calls a plugin with no guard, so the fix is the kit's and a
   `kit bump` here, as item 6's was; plugins out of process are the full answer
   ([roadmap](../roadmap.md) § Named but not built).
5. **Nothing stops a second Vix Mix**
   ([#34](https://github.com/thechimaeraproject/vix-mix/issues/34)). Did: Vix Mix in Plasma's
   Autostart, and started again from the launcher. Saw: two mixers for two hours on
   2026-11-10, with one setup, the same node names and the same apps between them; closing the
   first took the Wine host of the second's bridged plugin with it, which set off finding 4
   that evening, and the next two starts aborted while loading that plugin. Expected: one
   mixer, and a second start brings the first window forward. Step 9.
6. **Autostart can leave no mixer running**
   ([#35](https://github.com/thechimaeraproject/vix-mix/issues/35)). Did: logged out and in
   again within a few seconds (2026-11-11, 21:16). Saw: the autostart units started before the
   compositor, Vix Mix found no display and exited 1, and nothing started it again until it
   was started by hand. Expected: logged in, Vix Mix runs. Step 10.
7. **A JUCE plugin cuts the open-file limit of Vix Mix, and of everything it starts, to 8192**
   ([#41](https://github.com/thechimaeraproject/vix-mix/issues/41)). Did: ran Vix Mix from
   Autostart with a native JUCE plugin among its plugins and Windows plugins bridged by
   yabridge, beside Ableton Live in the same Wine prefix. Saw: Vix Mix and its yabridge hosts
   at a soft and a hard limit of 8192, where the session gives 1024 and 1048576; the prefix's
   wineserver, started by Vix Mix's bridge, born with that hard limit; and on 2026-11-21 the
   wineserver reaching it and crashing, which took Live and every bridged plugin in Vix Mix
   with it. JUCE lowers both limits to 8192 as its module loads into a process whose soft
   limit is below that, and a hard limit once lowered cannot be raised again. Expected:
   loading a plugin leaves the limit of Vix Mix and of what it starts as the session gave it.
   Until it is fixed, a systemd drop-in on Inochi starts Vix Mix's unit with a soft limit of
   65536. Step 8.
8. **Two games are one app, and a game is named for its sound library** (daily use, reported
   2026-12-15). Did: VRChat on Voice, then ticked ARC Raiders, both Proton games, on System.
   Saw: VRChat moved to System as well, though the list named the two apart; STRAFTAT listed
   as "FMOD Ex App" and BeamNG.drive as "FMOD Audio". Every Proton game's binary is Wine's
   `wine64-preloader`, which `AppRef::matches` took for an identity, and FMOD names every game
   that uses it. Expected: each game its own app, listed by its own name. Step 13.

What the user saw hold in that pass is struck through below (items 6, 8, 11 and 12). The pass
measured nothing: the figures of items 1, 2 and 5 are still to take. Going in, the goal was the
fifteen items below.

## Read first

- [cookbook/install-on-fedora.md](../cookbook/install-on-fedora.md) and
  [cookbook/by-hand-pass.md](../cookbook/by-hand-pass.md): the procedure.
- [Handoff 08](08-packaging-and-first-real-test.md)'s status line: what it shipped and why its
  step 4 waited.
- [reference/host.md](../reference/host.md) § Every poll and § Shutdown,
  [reference/pipewire.md](../reference/pipewire.md) § Latency and § Verification,
  [reference/app.md](../reference/app.md) § What a frame draws.
- [Handoff 03](03-pipewire-backend.md)'s record (the two-minute run) and
  [handoff 06](06-host-and-integration.md)'s (the verifiers' notes).

## What this round owns, what others keep

Each step owns the crate it fixes and that crate's reference doc, as the lane that built the
crate did: `vixmix-host` with [reference/host.md](../reference/host.md), `vixmix-pipewire` with
[reference/pipewire.md](../reference/pipewire.md), the window in `app/` with
[reference/app.md](../reference/app.md), and the packaging files in `packaging/linux/` with
[install-on-fedora.md](../cookbook/install-on-fedora.md). A cookbook an item corrects is this
round's for that edit. Every other crate stays as it is. The shared contracts still change only
through a change request in [build-map.md](../build-map.md) § Change requests, agreed in the
main session, and a fix the kit owns (item 6) is a kit issue and a `kit bump`, never a patch
here.

## Steps

1. **Install** by [install-on-fedora.md](../cookbook/install-on-fedora.md) (step 3 or 1) and
   start Vix Mix from the KDE launcher: handoff 08's acceptance is that it installs by the
   documented path and appears in the launcher with its icon (item 11). Done 2026-11-10, from
   the RPM (step 5).
2. **Run [the by-hand pass](../cookbook/by-hand-pass.md)** ([#19](https://github.com/thechimaeraproject/vix-mix/issues/19) tracked it), steps 1 to 12 in one sitting,
   checking the items below where they come up. Write every failure into the Goal. Ran
   2026-11-10 as hours of daily use rather than in one sitting; #19 is closed.
3. **Record the figures**: the latency at 128, 256 and 512 and the `pw-top` ERR count at 256 in
   [reference/pipewire.md](../reference/pipewire.md) § Latency (item 2), and flip handoff 08's
   status line to say its step 4 ran. The status line is flipped; the figures were not taken
   on 2026-11-10 and stay open (items 1, 2 and 5).
4. **Write the steps**: one per finding, naming the crate and its reference; an item below that
   held is struck through with the date, one that did not becomes a step. Steps 5 and 6 are
   the pass's two findings; step 7 is the one daily use found after it.
5. **Describe a bundle that must be loaded in a child process**
   ([#26](https://github.com/thechimaeraproject/vix-mix/issues/26)): `vixmix-plugins` with
   [reference/plugins.md](../reference/plugins.md) § Scanning and the cache, the host's boot
   ([reference/host.md](../reference/host.md) § Boot) and the app's `--scan-bundle`
   ([reference/app.md](../reference/app.md)). A crash, a refusal or a wait past the bound
   marks that one bundle failed, the scan goes on, and the scan cache keeps the failure as it
   keeps any other. Loading a plugin into a channel stays in process. Built 2026-11-10:
   `Catalog::rescan_with` and `vix-mix --scan-bundle` (change request 13); a bundle with a
   readable `moduleinfo.json` is still described in process, since that runs none of its code.
   Its tests load a test plugin that aborts and one that never answers through a real child.
   Still to do by hand on Fedora: Rescan plugins with the plugin that aborted (Saturation Knob
   through yabridge, taken off yabridge's blacklist): Vix Mix stays up, the toast names the
   bundle, and the plugins after it are found.
6. **A DSP load that reads steadily**
   ([#25](https://github.com/thechimaeraproject/vix-mix/issues/25)): `vixmix-engine`
   ([reference/engine.md](../reference/engine.md) § Meters and stats), `vixmix-host` and the
   header's display in the app. The figure is the busy time over the budget across a short
   window, and the most expensive cycle stays visible as a peak. Built 2026-11-10 (change
   request 12): the tick keeps its busy time and its worst cycle, the host reads the load over
   250 ms and holds the worst cycle for a second, and the header shows the average with a peak
   tick on its bar, tenths below 1 %, and the number in the warning colour while a cycle is
   over its budget. The look gate's reference capture was retaken for the tick
   ([reference/app.md](../reference/app.md) § The capture). Still to do by hand on Fedora: the
   plugin that showed it, at a quantum of 256, reads a steady figure.
7. **A device that asks for small memory blocks**
   ([#37](https://github.com/thechimaeraproject/vix-mix/issues/37)): the window in `app/` ([reference/app.md](../reference/app.md) § The shell). wgpu
   takes GPU memory in blocks, and its default hint reserves a 64 MiB one for memory the CPU
   writes, which on an NVIDIA card without Resizable BAR comes out of BAR1 and stays mapped
   while the mixer runs. Built 2026-11-13: `gpu::device_descriptor` asks for
   `MemoryHints::MemoryUsage` (4 MiB and 8 MiB blocks), the window and the capture both make
   their device from it, and a test reads what the allocator reserved after one upload the
   size of a frame's (12 MiB on the RTX 3090, 192 MiB with the default hint). Measured that
   day on Inochi with `--fake`: the largest `/dev/nvidia0` mapping 64 MiB on the installed
   build and 4 MiB on the fix, video memory 221 MiB and 41 MiB, and the look gate's capture
   byte for byte the reference. Still to do by hand on Fedora: with the fixed RPM installed
   and running as the mixer, the issue's two commands show a 4 MiB mapping and BAR1 about
   60 MiB lower on the idle desktop.
8. **A soft open-file limit raised before a plugin can lower the hard one**
   ([#41](https://github.com/thechimaeraproject/vix-mix/issues/41)): the app
   ([reference/app.md](../reference/app.md) § The shell; `app/src/limits.rs`). JUCE lowers
   both limits to 8192 only where the soft one is below that, so `main` raises the soft limit
   first of all, whatever the run is for, and a plugin loaded later finds nothing to lower;
   the hard limit is never touched, and the scan's children and every program a plugin starts
   inherit both. Built 2026-11-30: the soft limit goes to 65536, or to the hard limit where
   that is lower, and one already there is left alone. Not to the hard limit itself, which
   the issue suggested: what Vix Mix starts inherits the soft limit too, a program that walks
   every file number it could hold pays for one in the millions, and 65536 is what the
   drop-in on Inochi has run with since 2026-11-21. Tests hold the choice of limit, and the
   program itself is started at 1024 and read from `/proc` while it runs. Checked by hand on Fedora by the user on 2026-11-30, before the merge
   ([#41](https://github.com/thechimaeraproject/vix-mix/issues/41) closed): Vix Mix started
   with a JUCE plugin among its plugins keeps its raised soft limit and the session's hard
   one, and so does a yabridge host it starts. Once the RPM with this fix is the one
   installed, inochi-bootstrap's `10-nofile.conf` drop-in for Vix Mix's unit has nothing left
   to do.
9. **One mixer a session**
   ([#34](https://github.com/thechimaeraproject/vix-mix/issues/34)): the app in `app/`
   ([reference/app.md](../reference/app.md) § The shell, One mixer a session and Brought
   forward, and § The control socket) and the control protocol's `raise`
   ([reference/control.md](../reference/control.md) § A request; change request 16). Before
   anything else, the real host's process takes a lock it holds for its whole life; a second
   start finds it held, asks the running mixer over its control socket to bring its window
   forward with its launcher's token, says so, and exits 0 having started nothing. Built
   2026-11-30: `app/src/guard.rs` takes `$XDG_RUNTIME_DIR/vix-mix/mixer.lock` (one for the
   session whatever the profile; the profile's configuration directory with no runtime
   directory and on Windows) before the event loop exists, the holder writes its process id
   and, once it is open, its socket's path into it, and the second start reads the path from
   there (waiting up to 5 s for a mixer still booting). `vix-mix ctl raise [token]` asks the
   same by hand. The window un-minimises, asks for the focus and, without it, for attention:
   all winit offers a window that exists. It cannot use the token on one (only on a window it
   is making), so the token travels and is logged. Measured that day on Inochi with `--fake`:
   a minimised window sent `vix-mix ctl --fake raise` while another program's Wayland window
   was active came back un-minimised and focused, so KWin does take the request there; a
   window behind another X11 window, which KWin may only mark as wanting attention, was not
   measured. Tested: a
   killed holder's lock taken by the next start, the second start's whole path against a
   real socket in-process and as the program with an emptied environment (exit 0, the token
   delivered, no event loop), `raise` through the service and the window's control, and the
   window's side on a fake window. Checked by hand on Fedora by the user on 2026-11-30, before the merge
   ([#34](https://github.com/thechimaeraproject/vix-mix/issues/34) closed): the by-hand pass's
   step 12 bullet, Vix Mix running and started again from the launcher, one mixer left. Should
   KWin ever only mark the window as wanting attention, the next step is the X11 path winit
   does not offer: set `_NET_STARTUP_ID` on the window and send `_NET_ACTIVE_WINDOW` with a
   fresh timestamp through a connection of the app's own.
10. **Start at login, and wait for the session's display**
    ([#35](https://github.com/thechimaeraproject/vix-mix/issues/35)): the window in `app/`
    ([reference/app.md](../reference/app.md) § The shell, § Popovers) and
    [install-on-fedora.md](../cookbook/install-on-fedora.md) step 5. The user chose a switch
    and a wait, not a user service with `Restart=`. Built 2026-11-30: started with no display
    by systemd itself (`INVOCATION_ID` set and `SYSTEMD_EXEC_PID` its own pid, which a mixer
    typed in a terminal, a text console or over SSH never is), `main` reads
    `systemctl --user show-environment` every 250 ms for at most 60 s until a display whose
    socket is there appears (a Wayland one alone waits 2 s more for XWayland's), takes
    `DISPLAY`, `WAYLAND_DISPLAY` and `XAUTHORITY` into the process before any thread exists,
    and goes on; past the bound it exits 1 saying to start it from the launcher. Preferences
    has Start at login, a tick row that writes or removes
    `~/.config/autostart/org.chimaeraproject.vixmix.desktop` (the entry Plasma's Autostart
    settings list, read from the file, so one made there shows as on), with the packaged
    entry's name, icon and window class and this program's absolute path; a note in its place
    under `--fake`. Its tests script the manager (a display on the third poll, none ever, a
    manager that cannot be asked, quoted values) and write entries in folders of their own;
    `desktop-file-validate` passes the entry. Checked by hand on Fedora by the user on 2026-11-30, before the merge
    ([#35](https://github.com/thechimaeraproject/vix-mix/issues/35) closed): the by-hand pass's
    step 13, logouts and logins at once with Start at login ticked, the mixer up after each.
11. **The plugin scan beside the window**
   ([#16](https://github.com/thechimaeraproject/vix-mix/issues/16)): `vixmix-plugins`
   ([reference/plugins.md](../reference/plugins.md) § The scan beside the window), the host's
   boot and every poll ([reference/host.md](../reference/host.md) § Boot and § The plugin
   scan) and the window's header and browser ([reference/app.md](../reference/app.md)
   § What a frame draws and § The plugin browser). A first start, or one after many plugins
   were installed, showed nothing until every new bundle was described, one child process at a
   time; the menu's Rescan plugins froze the window as long; and a bundle that failed was a
   toast and a log line only (#26's Check asked for it in the plugin list). Built 2026-11-30
   (change request 17): boot loads the catalog `plugins.ron` kept and goes on to the
   instances, the engine and the backend while a `PluginScan` runs; with the app's child
   processes the walk and each child's wait run on the scan's own thread, which runs no plugin
   code, and an in-process scan (the fallback, the tests) runs a bundle a poll on the UI thread,
   where loading a module belongs. Its progress crosses in a slot (latest wins) and its outcome
   once, through a channel of one. While it runs an insert whose plugin cannot be made passes
   audio through and its slot says the scan may still find it; at its end the catalog is the
   new one, every insert that failed is tried again (one the scan found plays, one it did not
   is called missing once), and `PluginsRescanned` is reported. The window says how far it is
   (`HostEvent::PluginScan`, at most ten a second): in the browser's footer, or at the header's
   right while the browser is shut ("Scanning plugins · 3 of 40 · Pro-Q 3.vst3"). The browser's
   nav has Failed, listing each bundle the record keeps as failed with why and a note that
   Rescan plugins tries it again; nothing in it can be added. Rescan plugins during a start's
   scan follows it once; during a rescan it is that rescan; a plugin folder changed in
   Preferences waits for the next scan. A quit stops the scan first: its child is killed with
   its process group (the test with a plugin that never loads quits in well under a second),
   and what it described is kept. The look gate's capture is byte for byte the reference.
   Checked by hand on Fedora by the user on 2026-11-30, before the merge
   ([#16](https://github.com/thechimaeraproject/vix-mix/issues/16) closed): the issue's own
   Check, [by-hand-pass.md](../cookbook/by-hand-pass.md) step 2, a first start with the
   machine's plugins that does not read as a hang, and a Rescan plugins with the yabridge
   plugins, the window answering throughout.
12. **A frame for the meters alone**
    ([#17](https://github.com/thechimaeraproject/vix-mix/issues/17), item 13): the window in
    `app/` ([reference/app.md](../reference/app.md) § Two ways to draw a frame). While nothing
    but the meters changes, a frame paints the faders again over the last pass's tessellation
    and skips egui's pass, and draws exactly what the pass would. Built 2026-11-30:
    `app/src/meters_frame.rs`. Each pass is kept, tessellated a run at a time with each fader a
    run of its own; the faders are found in egui's output between markers their painting is
    wrapped in, recorded as painted, and painted again by the kit's own `paint_meter_fader`,
    which must give each one's shapes exactly or every frame is a pass. A frame is of the
    meters alone only after a pass egui asked no repaint of, with no input but the time, the
    host's stats as the header drew them, and nothing else since (a poll with news, a control
    request, a window event, a gesture, the window shown, hidden or resized). Tests run both
    paths over the same states (levels across the travel, clipping, peaks falling, a hot and a
    muted fader, two pixels a point, the browser and a dragged insert over a meter) and compare
    their tessellations exactly, and pin each thing that forces a pass. `--dump-png` is byte
    for byte the look gate's reference. Measured that day on Inochi, release builds, `--fake` at 60 frames a
    second, as [reference/app.md](../reference/app.md) § Verification measures it: 3.4 to
    3.7 % of one core before, 1.8 to 2.0 % after, 1479 of 1500 frames of the meters alone.
    Still to do by
    hand: on Windows, the same figure, as [reference/app.md](../reference/app.md)
    § Verification takes it (`--fake --quit-after-frames 1500` from a release build; the
    process's CPU time from 4 s to 24 s over 20 s, from PowerShell's `Get-Process`), which the
    log line's count of frames of the meters alone should show at nearly all of them; and on
    Fedora, the window running as the mixer: a fader dragged, a popover opened and a toast
    shown over moving meters, each drawn at once and left as it should be when it ends.
13. **Each game its own app, listed by its own name** (Goal item 8): the model
    ([reference/model.md](../reference/model.md) § The setup) and the window's app list and
    header ([reference/app.md](../reference/app.md)). Built 2026-12-15, change request 18:
    `AppRef::matches` takes no runtime's binary (Wine's loaders, `dotnet`, `java`, …) and no
    Flatpak launcher's app id (Steam, Bottles, Lutris, Heroic) for an identity, so two Proton
    games are told apart by the name Wine gives them; `AppRef::label` shows the binary without
    its platform suffix where the name is a sound library's (`STRAFTAT`, not "FMOD Ex App"),
    and a Wine program's name without `.exe`. The setup's stored apps are unchanged, so
    nothing migrates. Tests pin both against the apps of the user's own setup. Still to do by
    hand: on Fedora, VRChat on Voice and ARC Raiders ticked on System, each staying where it
    was put, and STRAFTAT listed by its name.

## Open going in

1. **The two-minute run at 256 without an xrun, with realtime scheduling.** Where:
   `two_minutes_at_256_without_an_xrun` in `crates/vixmix-pipewire/tests/headless.rs`;
   [reference/pipewire.md](../reference/pipewire.md) § Verification; handoff 03's record. The
   container passed it every run, but a container has no realtime budget, so handoff 03's
   acceptance stays open until a shell with realtime scheduling runs it. Check: on Fedora, run
   [Run a headless PipeWire](../cookbook/run-headless-pipewire.md) steps 3 and 6 against a
   daemon of its own, never the desktop's (the tests write routings WirePlumber remembers), in a
   shell started as below, which keeps its socket, its session bus, its drop-in and
   WirePlumber's state off the desktop's; PipeWire asks RTKit for the data thread's priority
   there. Zero ERR on every node of ours over the window meets the acceptance; record the run
   in pipewire.md § Verification.

   ```bash
   env -u XDG_RUNTIME_DIR -u DBUS_SESSION_BUS_ADDRESS \
     XDG_CONFIG_HOME="$(mktemp -d)" XDG_STATE_HOME="$(mktemp -d)" bash
   ```

2. **The latency and the xruns at 256 on real devices.** Where: the by-hand pass steps 10 and
   11; [reference/pipewire.md](../reference/pipewire.md) § Latency, beside the estimate (about
   three quanta, 16 ms at 256). Check: the three `jack_iodelay` figures, the date, the interface
   and the kernel, and the ERR count the `vix-mix.*` rows of `pw-top` reached in five minutes at
   256, with what was happening when one moved. Seen 2026-11-10, not measured: hours at a
   quantum of 256 with the header's xrun count not moving.
3. ~~**Vix Mix started again within milliseconds of quitting can leave a playing app routed but
   silent.**~~ **Held 2026-11-11 on a current PipeWire; the older one's own where it breaks,
   and not worked around** ([#13](https://github.com/thechimaeraproject/vix-mix/issues/13)).
   Measured in two containers with
   `a_mixer_started_again_at_once_takes_the_playing_app_back_into_its_channel`
   (`crates/vixmix-host/tests/headless.rs`, on request;
   [reference/host.md](../reference/host.md) § Verification), which quits the host and boots
   it again with nothing in between while `pw-play` plays. With PipeWire and WirePlumber as
   Fedora 44 ships them, which Inochi runs: 200 rounds with 0 to 40 ms between the quit and
   the boot, and the player was back in Music and heard every time. As Ubuntu 24.04 ships
   them, which CI runs: a boot 0 or 20 ms after the quit left the player linked into Music,
   erring every cycle and silent, on the first round of every run, and a boot from 50 ms on
   did not (six rounds each at 50, 100, 200, 400 and 800 ms). The fix this item proposed was built and did not
   help there: with the backend waiting at the quit until the player had left Music's sink,
   the player left within a millisecond of its routing being cleared and was on the default
   device three milliseconds later, and it still broke when the new mixer routed it back 21 ms
   after that. So nothing waits for it. What breaks is that PipeWire, when a stream is moved
   again while the graph is still changing under it, and a mixer does not start within 50 ms
   of the last one's quit unless a test boots it in the same process. The test that runs in
   CI keeps its wait before it boots again. Still to do by hand on Fedora, as a last look
   with a real app: quit Vix Mix and start it again as fast as you can while Spotify plays,
   several times; Spotify plays on in Music. Was: seen with
   `pw-play` in the container: the player kept playing through the quit and was moving back to
   the default device when a mixer booted again at once routed it into its channel, while the
   graph was still moving to the player's own quantum; the player's node then erred every cycle
   and went away. A mixer started a second later did not break it, so
   `crates/vixmix-host/tests/headless.rs` waits for the player to settle before it boots again,
   and the by-hand pass step 9 asks you to note how soon after the quit you started Vix Mix
   (its "a player restarted into its channel" is that player, routed back by the mixer started
   again). Check: in step 9, quit Vix Mix and start it again at once while Spotify plays,
   several times. If Spotify ends silent, shutdown should wait, bounded, until each app it
   routed home has left our sinks before `Backend::disconnect`
   ([reference/host.md](../reference/host.md) § Shutdown; `vixmix-host`, with the backend
   reporting the move), and step 9's sentence should say the mixer, not the player, started
   again.
4. ~~**Monitor's device gone, with Master on "No device".**~~ **Fixed 2026-11-10**
   ([#14](https://github.com/thechimaeraproject/vix-mix/issues/14)): while the Master source
   has the tick and the device the setup names for Monitor is not among the devices the backend
   reports, a toast (once for that device) and the idle banner name the device and say the
   mixer waits for it; the banner while nothing drives the mixer names it too
   ([reference/host.md](../reference/host.md) § Every poll and the state on PipeWire). Its
   tests compile only on Linux, so CI's Linux leg proves them. Narrower than the issue asked,
   on purpose: Monitor's stream refused on a device that is there now says nothing, where it
   said "is not there" before, which was false and could repeat each second as the backend
   tried again. Still to do by hand on Fedora: the check below. Was: where,
   `crates/vixmix-host/src/audio.rs`. The toast "Monitor's output device is not there…" is said
   only when Master out takes the tick; with Master on "No device" the tick moves to the Master
   source instead and nothing is said, and the idle banner asks to pick a Monitor device
   although one is named and merely absent. Check: with step 3's outputs (headphones on
   Monitor, Master on "No device"), unplug the headphones: the window should name the missing
   device and say it waits for it; plug them back and Monitor plays again.
5. **The click at a quantum change.** The by-hand pass step 10 says one short click at each
   change; measured, the click comes only when the quantum grows, it counts as one xrun in the
   mixer's stats, and the ERR of the `vix-mix.*` rows in `pw-top` does not move. Check it with
   real devices (256 to 512: one click and the header's xrun count up one; 512 to 256: none),
   then make the by-hand pass step 10, the `graph` bullet of
   [reference/host.md](../reference/host.md) § Acting on a command, and
   [reference/pipewire.md](../reference/pipewire.md) § Latency and § Verification say so.
6. ~~**`/usr/lib64/vst3`.**~~ **Held 2026-11-10** (the user's pass: packaged plugins appeared
   in the browser with no folder added). The kit's `default_search_dirs` now lists it, where
   Fedora's packages install VST3 plugins
   ([kit issue 201](https://github.com/thechimaeraproject/chimaeraproject-kit/issues/201), taken
   with handoff 07's bump; the workaround lines are gone from the by-hand pass step 1 and
   install-on-fedora.md step 4). Check: `rpm -qla | grep -F .vst3/ | cut -d/ -f1-5 | sort -u`
   names bundles under `/usr/lib64/vst3`, and their plugins appear in the browser with no folder
   added.
7. ~~**The first start.**~~ **Fixed 2026-11-30**
   ([#16](https://github.com/thechimaeraproject/vix-mix/issues/16), step 11): the scan runs
   beside the window, which opens at once and says how far it is, and the browser lists the
   bundles that failed. Monitor's device on a first start stays as it is, by the user's
   decision of 2026-11-30: the banner asks for it, because after a reinstall or an update the
   session's default output is likely to be one of Vix Mix's own devices, and Monitor picked
   from it would play the mixer into itself ([charter.md](../charter.md) § Decisions). Step
   11's check was run by hand on Fedora on 2026-11-30, before the merge. Was: the scan of every VST3 bundle ran before the window
   opened, with nothing on screen, and Monitor's device was not picked on a first start (the
   banner asks). Check: how long the first start takes with the machine's plugins and whether
   the wait reads as a hang; whether Monitor should start on the default output. Both were the
   user's call; a progress display needed the scan off the window's first frame (`vixmix-host`
   and the app).
8. ~~**What the window shows for the backend's states.**~~ **Held 2026-11-10** for the states
   the user's pass met (each said what to do); the gap already known is item 4. The banner says
   the backend's state (PipeWire's refusal, the mixer idle with what would drive it, the daemon gone), the host's
   notices and refusals go to the toast line, and an insert playing as a pass-through is marked
   on its slot with the host's why under the pointer (`app/src/ui.rs`, `app/src/toast.rs`,
   `app/src/well.rs`; [reference/app.md](../reference/app.md) § What a frame draws). Check each
   state on the real desktop, and that each says what to do: connecting (the start), idle with
   nothing to drive it (no output on either mix and nothing recording "Vix Mix Master"), idle
   with only the Master source (an app recording it starts the mixer), running, the daemon gone
   (`systemctl --user restart pipewire pipewire-pulse wireplumber`), Monitor's device gone, a
   plugin missing (a bundle renamed), a scan failure.
9. ~~**The window's entry in the task manager, and the launch feedback.**~~ **Fixed
   2026-11-11** ([#18](https://github.com/thechimaeraproject/vix-mix/issues/18)): the app
   names its windows, the editors' too (the app id `org.chimaeraproject.vixmix` on Wayland,
   the class `vix-mix` on X11), reads the launcher's activation token before the host boots,
   makes its window with it and takes it out of the environment so no child of the plugin
   scan inherits it, and the desktop entry says `StartupNotify=true`; a test holds the entry
   and the names together ([reference/app.md](../reference/app.md) § The shell). Found on the
   way, on Plasma's Wayland session: the launcher hands an app only `XDG_ACTIVATION_TOKEN`,
   which the XWayland window cannot use, and KWin ends the feedback itself when a window of
   the launched entry is activated; it files ours under the entry through `StartupWMClass`
   (read from KWin for the running window). So on that session the fix shows nothing new: it
   is for an X11 session, where the token is the window's to use, and for a session with no X
   display, where the window had no app id. Seen by hand with `--fake`: the class and the
   token on the X11 window, the app id on the Wayland one. Still to do by hand on Fedora:
   after a start from the launcher, the bouncing cursor and the task manager's launch entry go
   when the window appears. Was: where,
   `packaging/linux/org.chimaeraproject.vixmix.desktop` and `app/` (the window, lane 05). winit
   gives an X11 window the class `vix-mix`, the binary's name, which the desktop entry's
   `StartupWMClass` matches; on Wayland it sets no app id unless the app names one, so Plasma
   guesses from the process. The entry leaves `StartupNotify` out, because the app does not yet
   read the activation token the launcher hands it (`XDG_ACTIVATION_TOKEN` on Wayland,
   `DESKTOP_STARTUP_ID` on X11): `true` would promise it does, `false` would turn the feedback
   off where `StartupWMClass` ends it. Check: the running window's task-manager entry and title
   bar show the icon, on XWayland, where the window runs under KDE's Wayland session (its event
   loop is X11 whenever `DISPLAY` is set, handoff 05), and on Wayland only with no X display;
   and after a start from the launcher, whether the bouncing cursor and the task manager's
   launch entry go when the window appears or stay until Plasma's timeout. If the icon is
   generic, the app names its window with winit's `with_name` (the app id
   `org.chimaeraproject.vixmix` on Wayland, the class `vix-mix` on X11). If the feedback stays,
   the app reads the token with winit's `EventLoopExtStartupNotify::read_token_from_env`, makes
   its window `with_activation_token` (`WindowAttributesExtStartupNotify`), calls
   `reset_activation_token_env` so no child process inherits it, and the desktop entry then
   says `StartupNotify=true`. Seen 2026-11-10: the icon reads in the launcher and the task
   manager; the launch feedback was not checked.
10. ~~**Logging out with apps routed.**~~ **Fixed 2026-11-11**
    ([#12](https://github.com/thechimaeraproject/vix-mix/issues/12)): `SIGTERM`, `SIGINT` and
    `SIGHUP` ask the window to close, which runs the shutdown order as its close button does
    and ends the process with 0; a second one, while that close has not ended it, does what
    the signal always did, so a close that hangs can still be stopped
    ([reference/app.md](../reference/app.md) § The shell; `app/src/signals.rs`, tested for
    each signal in a process of its own). Seen by hand with `--fake`, on X11 and on Wayland:
    the log says who asked and the exit code is 0. Still to do by hand on Fedora, with the
    real host: `pkill vix-mix` with Spotify in Music leaves Spotify on the default output and
    the setup as it was, and so does logging out and in again. Was: where, `app/src/main.rs`
    (no signal handling) and [reference/host.md](../reference/host.md) § Shutdown. A window
    asked to close (Plasma's logout should ask) runs the shutdown order; a `SIGTERM` (`pkill
    vix-mix`) ends the process without it, as `pkill -9` does in the by-hand pass step 9.
    Check: log out with Spotify in Music and log in again: the setup as it was, Spotify on the
    default output; then the same after `pkill vix-mix`. If an app is left on a sink that is
    gone, or the setup lost a change older than a second, the app takes `SIGTERM` as a close
    request.
11. ~~**The install itself.**~~ **Held 2026-11-10 for the RPM**: installed with `dnf` from the
    build's artifact (install-on-fedora.md step 1), started from the launcher, the icon reading
    in the launcher and the task manager; the RPM's own build runs `desktop-file-validate` and
    `appstream-util validate-relax` with Fedora's versions. Not checked, because the pass built
    nothing on the machine: that step 1's `dnf` list is all a build from source needs (a
    package the build still asks for is a finding). Where: `packaging/linux/` and
    [install-on-fedora.md](../cookbook/install-on-fedora.md), built and validated only in the
    Ubuntu container before (handoff 08's record).
12. ~~**The by-hand pass starts from the launcher.**~~ **Done 2026-11-10**: with item 11 held,
    the by-hand pass steps 1 and 2 point at install-on-fedora.md for the install and start Vix
    Mix from the launcher rather than repeating the `dnf` list and
    `cargo run --release -p vix-mix`, so every later pass proves the install too.
13. ~~**A frame for the meters alone.**~~ **Fixed 2026-11-30 on Fedora**
    ([#17](https://github.com/thechimaeraproject/vix-mix/issues/17)): step 12. While nothing
    but the meters changes, a frame paints the faders again over the last pass's tessellation
    and skips egui's pass; tests compare both paths' tessellations exactly over the same
    states, and `--dump-png` is byte for byte the look gate's. Of one core on Inochi in a
    release build, 3.4 to 3.7 % before and 1.8 to 2.0 % after, so under 5 % on Fedora; the
    Windows figure is still to be taken by hand (step 12 says how). Was: where,
    `app/src/app.rs` and `app/src/ui.rs`; [reference/app.md](../reference/app.md)
    § Verification (the CPU bullet) and [handoff 05](05-app.md)'s CPU deviation. The main
    session ruled handoff 05's "60 fps under 5 % CPU" per machine, met at 0.16 to 0.46 % on
    the 24-core Windows machine; of one core the window takes 3.8 to 6.3 % in a release build
    and 5.5 to 11 % in a debug one at 60 frames a second. Build: when nothing but the meters
    changed since the last frame, draw the meters over the console's last tessellation and
    skip egui's pass (about 0.6 ms of the debug build's 1.1 ms frame), a second drawing path
    that must know everything that can change. Check: the per-core figure, measured as the
    reference measures it, under 5 % in a release build on Windows and on Fedora, and
    `--dump-png` still byte for byte the look gate's.
14. ~~**Change request 10.**~~ **Fixed 2026-11-10**
    ([#11](https://github.com/thechimaeraproject/vix-mix/issues/11)): `Host::resize_editor`
    is on both hosts and the editor windows call it when a window says it took a new size
    (never a size with no area, one the window has left, or the one its plugin already has, so
    nothing goes round); the bound of sixteen extra plugin folders is the model's
    (`Prefs::MAX_PLUGIN_DIRS`), refused by `SetPrefs` and at load with the fix. Tests pin both;
    the references are [host.md](../reference/host.md), [model.md](../reference/model.md) and
    [app.md](../reference/app.md). Still to do by hand, on Windows and on Fedora: an editor
    whose plugin asks for a new size draws at that size with no strip of the old one. Was:
    where, `crates/vixmix-host` (`Host::resize_editor` in both hosts, `FakeHost`'s doing
    nothing), `crates/vixmix-model` (`Command::SetPrefs`) and `app/src/editors.rs` (the call,
    on the editor window's `Resized`); [build-map.md](../build-map.md) § Change requests, row
    10, agreed 2026-11-04. Build: the host tells an editor's plugin the size its window took
    (`EditorSession::resize`, which the kit does asynchronously), and the model refuses a
    seventeenth extra plugin folder with the window's words (remove one first), as
    `popover::MAX_PLUGIN_DIRS` holds it today. Check: an editor whose plugin asks for a new
    size draws at that size with no strip of the old one, on Windows and on Fedora; a
    seventeenth folder, sent by any means, is refused with the fix.

15. ~~**Preferences: the Tab order of the folder field and its Add button.**~~ **Fixed
    2026-11-10** ([#15](https://github.com/thechimaeraproject/vix-mix/issues/15)): the field is
    registered before the button, Tab goes from the field to Add and Shift+Tab back, Add shows
    the focus ring when Tab reaches it, and nothing moved on screen; a test pins the order.
    Was: where, `app/src/popover.rs`, `folder_field` registers the Add button before the folder text field,
    so Tab from the field goes to Done and Shift+Tab goes back to Add, the reverse of the
    visual order (the field, then Add). Fix: lay the field out before the button, and pin it
    with a test (Tab from the folder field focuses the add-folder button). Polish; it predates
    lane 05's closing round.

## Files you own

Set by the pass: each step names the crate it fixes and the reference it updates, and those
crates' lanes have shipped, so this round's steps own those files. Going in: this handoff, the
cookbooks and references the items name, and the measured figures in
[reference/pipewire.md](../reference/pipewire.md).

## Acceptance

- The by-hand pass has run on Fedora KDE and every failure is in the Goal with what was done,
  seen and expected.
- Every item above is struck as held, with the date, or fixed by a step with a test where a
  test can pin it.
- The by-hand pass's failed steps pass on a second run; `dev check` is green; handoff 08's
  status line says its step 4 ran.

## Out of scope

New features: the Windows backend, plugin isolation, the RPM spec and a COPR
([roadmap](../roadmap.md) § Named but not built).
