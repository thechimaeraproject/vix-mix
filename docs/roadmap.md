# Roadmap

**As of 2026-11-30.** What is built, what is next, and what the docs name that nobody has
built. A lane that ships flips its rows here in the same commit as its handoff's status line;
the [build map](build-map.md) holds the order and the conflict rules.

**In short.** Everything the first version set out to do is built and in daily use on Fedora
KDE: eight channels of hardware inputs or apps, VST3 chains on every channel and both mixes,
Monitor and Master with Master as a microphone, the plugin browser and editors, saving and
undo, packages for Fedora and other distributions, and control from other programs. What is
left of the first round of fixes is a few measurements and checks by hand, and one crash the
kit's VST3 host must fix (a plugin that throws while it plays). Later, and not started, among
others: plugins in processes of their own, a Windows backend, more than two mixes, chain
presets, and plugin editors under Wayland. The tables below are the detail.

## Built

| What | Where | Since |
|---|---|---|
| The workspace: five crates and the app, the toolchain pin, the kit's four crates at one tag | [handoff 00](handoffs/00-bootstrap.md) | 2026-11-04 |
| The shared contracts as compiling skeletons with real minimal behaviour: the setup and its commands, the taper, `setup.ron`, the engine snapshot; the engine's handoff, tick, meters and null backend; the catalog, rack and instances; the backend's signatures; the `Host` trait with `RealHost` and `FakeHost` | [reference/](reference/README.md) | 2026-11-04 |
| The window: a winit and egui-wgpu shell titled Vix Mix, its header, the no-backend banner, `--fake`, `--quit-after-frames` | [reference/app.md](reference/app.md) | 2026-11-04 |
| The look gate, passed by the user: prototype v5's theme and Plex fonts, the console drawn from the host, `--dump-png` and [its capture](design/prototype/egui-look-gate.png) beside the screenshot | [handoff 05](handoffs/05-app.md) step 1 | 2026-11-04 |
| The console as prototype v5, interactive over the `Host` trait, filling the window (the channels scroll sideways, Monitor and Master pinned at the right, the well and the faders taking the height): faders (a press away from the line jumps there, drag, Shift, double-click, keys), mute, link, the ear, MON/MST, the FX well with bypass, gear, bin and a scrolling list, inserts dragged within and between strips (Ctrl copies), the source and output panels, the add-channel menu, the plugin browser, the menu and preferences, toasts with Undo, plugin editor windows (X11 on Linux), 60 Hz pacing on a grid while the window can be seen and none while it is hidden; every gesture's command asserted headless | [reference/app.md](reference/app.md), [handoff 05](handoffs/05-app.md) | 2026-11-04 |
| The kit CLI: manifest, `dev` registry, hooks, skills, `kit-check-docs` | [kit-cli.md](kit-cli.md) | 2026-11-04 |
| CI: `check (linux)` with a headless PipeWire daemon, `check (windows)` | [kit-cli.md](kit-cli.md) | 2026-11-04 |
| The model: every command's `Applied` exact and proven against the diff, ids that never come back, `setup.ron` format 2 with the migration from format 1 and the rules checked at load | [reference/model.md](reference/model.md) | 2026-11-04 |
| The plugins: the scan with a per-bundle cache in `plugins.ron`, instances made to match a setup with the missing-plugin rule, the rack and the edit path from a plugin's editor to its lent processor, state, editor sessions; tested with a real VST3 plugin on Windows and Linux | [reference/plugins.md](reference/plugins.md) | 2026-11-04 |
| The engine's graph: chains on every channel and both mixes with each plugin lent once and shared between graphs, the MON/MST split, mix chains, replaced graphs dropped on the host thread (behind the acknowledgement, or at once when nothing ticks), setting instances up again for a new rate or new buses, pass-through problems, no allocation on the tick | [reference/engine.md](reference/engine.md) | 2026-11-04 |
| The PipeWire backend: the streams, the rings and their latency governor, the tick in the first output to run, the registry with app identity, routing by serial through the `default` metadata, `apply` diffing, reconnect; integration tests against a headless daemon; the two-minute run at 256 with zero xruns passes on a quiet machine and waits for a shell with realtime scheduling to be called met | [reference/pipewire.md](reference/pipewire.md) | 2026-11-04 |
| The cookbook for a headless PipeWire in CI, WSL2, a VM or a container | [cookbook/run-headless-pipewire.md](cookbook/run-headless-pipewire.md) | 2026-11-04 |
| The host: boot in order, PipeWire kept on Linux with every app routed as it appears, `Applied` acted on part by part, the debounced save, undo of a removed channel or insert (the model's restore commands, change request 2), pass-throughs and notices surfaced, shutdown in the kit's order; proven on the null backend with a real plugin on both legs and against the headless daemon on Linux | [reference/host.md](reference/host.md) | 2026-11-04 |
| The by-hand pass for the first real test on Fedora; it ran on 2026-11-10 as hours of daily use ([#19](https://github.com/thechimaeraproject/vix-mix/issues/19), closed), and [handoff 09](handoffs/09-round-1-fixes.md) holds what it found | [cookbook/by-hand-pass.md](cookbook/by-hand-pass.md) | 2026-11-04 |
| Packaging for Linux: the desktop entry, the icon and the AppStream metadata in `packaging/linux/` with `install.sh`, installed as an RPM (`packaging/linux/vix-mix.spec`, `dev rpm`, built with every crate vendored), after `cargo install` or from the release tarball (`dev package`), the RPM and the tarball both built by GitHub on `master` after every merge; proven in the Ubuntu container, and the RPM installed and started from the launcher on Fedora KDE (2026-11-10) | [cookbook/install-on-fedora.md](cookbook/install-on-fedora.md), [handoff 08](handoffs/08-packaging-and-first-real-test.md) | 2026-11-04 |
| The packaging finding: native, not Flatpak, with the evidence and the three options; the user took it (2026-11-10): an RPM | [charter.md](charter.md) § Decisions and § Rejected | 2026-11-04 |
| The kit lifts: the engine's meter bank and counters taken from the kit's `audio-io`, the console's meter faders, scale, peak hold and taper trait from its `egui-audio`, the copies deleted, the look gate's capture byte-identical | [kit-audio-io.md](kit-audio-io.md), [kit-egui-audio.md](kit-egui-audio.md), [handoff 07](handoffs/07-kit-lifts.md) | 2026-11-07 |
| The control from outside: every switch and fader of the console read, written and followed by another program of the user's, under an address each (`/ch/1/monitor/mute`); one request a line, each answered `ok` or `error:` with what to send instead; eight kinds of command and no other, so nothing is added, removed, moved or renamed from outside; a Unix socket one mixer holds, in the session's runtime directory, the user's alone; `vix-mix ctl` for one request, for `watch`, and as a relay of standard input and output; served on the window's thread, a change told to every follower whoever made it; run by hand against the example console, not yet on the mixer that plays | [reference/control.md](reference/control.md), [reference/app.md](reference/app.md) § The control socket, [cookbook/control-from-outside.md](cookbook/control-from-outside.md), [handoff 10](handoffs/10-control-socket.md) | 2026-11-16 |
| Devices over the control socket: the output a mix plays to and the input a hardware channel captures, read, set and followed (`/mix/monitor/device/name`), each with its description and whether it is there; the devices the machine has, listed under `/in` and `/out`, a device unplugged told as gone; set by the two commands the window's panels send, so a request sends ten kinds of command, never for an app channel; run by hand against the example console, not yet with a real device | [reference/control.md](reference/control.md) § Addresses and § What a write sends, [cookbook/control-from-outside.md](cookbook/control-from-outside.md) step 4, [handoff 11](handoffs/11-control-devices.md) | 2026-11-16 |
| The licence and the public docs: MIT in `LICENSE`, shipped in the RPM, the tarball and `install.sh`'s install; a README for people who use Vix Mix, the install cookbook led by the packages, and tutorials (a first mix, the console, troubleshooting) | [README](../README.md), [tutorial/](tutorial/README.md), [charter.md](charter.md) § Decisions | 2026-11-30 |

## Next

Wave 2, in parallel, each in its own worktree ([build map](build-map.md) § Waves):

| Lane | What it delivers | Status |
|---|---|---|
| [01 — Model](handoffs/01-model.md) | the whole setup as data, `Applied` proven against the diff, the taper, persistence with a migration seam | shipped 2026-11-04 |
| [02 — Engine](handoffs/02-engine.md) | chains lent through `Lender`, the dry/processed split, mix chains, the no-alloc proof with chains on | shipped 2026-11-04 |
| [03 — PipeWire backend](handoffs/03-pipewire-backend.md) | the streams, rings, tick election, registry, routing and reconnect, tested against a headless daemon | shipped 2026-11-04 (see Built) |
| [04 — Plugins](handoffs/04-plugins.md) | scan and cache, instances, the rack, state, editor sessions, tested with the kit's test plugin | shipped 2026-11-04 (see Built) |
| [05 — App](handoffs/05-app.md) | the look gate, then the console exactly as prototype v5 against `FakeHost` | shipped 2026-11-04 (see Built); its CPU acceptance met per machine (the main session's ruling); change request 10 applied in round 1 (2026-11-10, [#11](https://github.com/thechimaeraproject/vix-mix/issues/11)); a frame for the meters alone built in round 1 (2026-11-30, [#17](https://github.com/thechimaeraproject/vix-mix/issues/17)) |

Then wave 3: [06 — Host and integration](handoffs/06-host-and-integration.md), shipped
2026-11-04 (see Built; the acceptance's Fedora bullet is the by-hand pass, run 2026-11-10); then
[07 — Kit lifts](handoffs/07-kit-lifts.md), shipped 2026-11-07 (see Built), and
[08 — Packaging and the first real test](handoffs/08-packaging-and-first-real-test.md), shipped
2026-11-04 (see Built); its step 4, the by-hand pass, ran on 2026-11-10 as hours of daily use
on Fedora KDE and fills [09 — Round 1 fixes](handoffs/09-round-1-fixes.md), which holds its two
findings beside the fifteen items the earlier lanes left open for it, a third finding
that daily use made after the pass, and four more read from the machine since.

Round 1 is tracked as issues on the repository, one per item that is a fix and one for the pass
itself; an issue closes when its item is struck through in handoff 09.

| Issue | What | Handoff 09 |
|---|---|---|
| [#19](https://github.com/thechimaeraproject/vix-mix/issues/19) | the first real test on Fedora KDE: the by-hand pass, its figures and checks (the umbrella); closed 2026-11-10, the pass ran | items 6, 8, 11 and 12 struck; the figures of items 1, 2 and 5 not measured, open without an issue |
| [#26](https://github.com/thechimaeraproject/vix-mix/issues/26) | found by the pass: a plugin that aborts while loading takes the scan and Vix Mix down; fixed and closed 2026-11-10 | the Goal's first finding, step 5, built |
| [#25](https://github.com/thechimaeraproject/vix-mix/issues/25) | found by the pass: the DSP readout flickers between about 12 % and 0 %; fixed and closed 2026-11-10 | the Goal's second finding, step 6, built |
| [#37](https://github.com/thechimaeraproject/vix-mix/issues/37) | found in daily use after the pass: the window holds 64 MiB of an NVIDIA card's 256 MiB CPU-visible window (BAR1), where 4 MiB does; fixed 2026-11-13 | the Goal's third finding, step 7, built |
| [#11](https://github.com/thechimaeraproject/vix-mix/issues/11) | a plugin editor's window resizes without telling the plugin; the plugin-folder bound (change request 10); fixed and closed 2026-11-10 | item 14, struck |
| [#12](https://github.com/thechimaeraproject/vix-mix/issues/12) | SIGTERM and logout skip the shutdown order; fixed and closed 2026-11-11 | item 10, struck |
| [#13](https://github.com/thechimaeraproject/vix-mix/issues/13) | Vix Mix restarted within milliseconds of quitting can leave a playing app routed but silent; measured 2026-11-11: it holds on a current PipeWire and is the older one's own on Ubuntu 24.04, not worked around | item 3, struck |
| [#14](https://github.com/thechimaeraproject/vix-mix/issues/14) | no toast when Monitor's device goes while Master has no device; fixed and closed 2026-11-10 | item 4, struck |
| [#15](https://github.com/thechimaeraproject/vix-mix/issues/15) | Preferences: the Tab order of the folder field and its Add button; fixed and closed 2026-11-10 | item 15, struck |
| [#16](https://github.com/thechimaeraproject/vix-mix/issues/16) | the first start: the plugin scan before the first frame, Monitor's device not picked; fixed 2026-11-30: the scan runs beside the window with its progress shown, the browser lists the bundles that failed, and Monitor's device stays the banner's to ask, by the user's decision; checked by hand and closed 2026-11-30 | item 7, struck; step 11, built |
| [#17](https://github.com/thechimaeraproject/vix-mix/issues/17) | a frame for the meters alone, to get under 5 % of one core; built 2026-11-30: 1.8 to 2.0 % of one core on Fedora in a release build (3.4 to 3.7 before), the Windows figure still to take by hand | item 13, struck; step 12, built |
| [#18](https://github.com/thechimaeraproject/vix-mix/issues/18) | the window's app id on Wayland and the launcher's activation token; fixed and closed 2026-11-11 | item 9, struck |
| [#34](https://github.com/thechimaeraproject/vix-mix/issues/34) | found in daily use: nothing stops a second Vix Mix, and closing one of two aborted the other; fixed, checked by hand and closed 2026-11-30 | the Goal's fifth finding, step 9, built |
| [#35](https://github.com/thechimaeraproject/vix-mix/issues/35) | found in daily use: autostart after a quick logout and login starts before the session has a display, and no mixer runs; fixed 2026-11-30 (Start at login in Preferences, and a wait for the session's display); checked by hand across quick logouts and logins, and closed, 2026-11-30 | the Goal's sixth finding, step 10, built |
| [kit #219](https://github.com/thechimaeraproject/chimaeraproject-kit/issues/219) | found in daily use: a plugin that throws out of `process` aborts the mixer; the kit's `vst3-host` to fix, a `kit bump` here | the Goal's fourth finding |
| [#41](https://github.com/thechimaeraproject/vix-mix/issues/41) | found in daily use: a JUCE plugin, as its module loads, cuts the open-file limit of Vix Mix and of everything it starts to 8192, soft and hard; fixed 2026-11-30: the soft limit is raised at start, so the plugin finds nothing to lower; checked by hand and closed 2026-11-30 | the Goal's seventh finding, step 8, built |

Beside round 1, one lane the first build did not plan, taken with the user on 2026-11-16:

| Lane | What it delivers | Status |
|---|---|---|
| [10 — Control socket](handoffs/10-control-socket.md) | every switch and fader of the console read, written and followed by other programs: a Unix socket that speaks address lines, and `vix-mix ctl` as its command | shipped 2026-11-16 (see Built); its first use on the mixer that plays is the by-hand pass's step 12 |
| [11 — Devices over the control socket](handoffs/11-control-devices.md) | a mix's output and a hardware channel's input read, set and followed, and the devices the machine has listed | shipped 2026-11-16 (see Built); its first use with real devices is the by-hand pass's step 12 |

## Named but not built

- **A Windows backend**, `vixmix-cpal`, over the kit's `audio-io` crate with its device layer
  (handoff 07 lifted the crate; Vix Mix takes it without that layer today).
- **A COPR** that builds the RPM spec, so `dnf` updates Vix Mix (the charter's packaging
  decision). The repository and its licence are public; the COPR waits on the kit, whose
  crates its source package vendors. Until then the RPM is GitHub's artifact.
- **Releases on GitHub** with the RPM and the tarball attached, so a download needs no
  sign-in and outlives the 30 days a build's artifacts are kept.
- **Plugin isolation**: plugins out of process (v2), over the kit's planned `proc` crate.
- **Chain import and export**, a presets browser, MIDI and instruments.
- **More than two mixes.**
- **The lower-latency backend paths** handoff 03 records but does not build: inputs without
  rings through an arrival bitmask (one quantum less), and a single `pw_filter` node through
  `pipewire-sys`.
- **Editors on their own X11 connection**, so the console can run on Wayland.
- **More over the control socket** ([reference/control.md](reference/control.md)), each
  waiting for a caller that needs it: the meters; the commands that add, remove, move and
  rename, with an app channel's apps and the preferences; an OSC listener over UDP on the
  same addresses, for the controllers that speak only OSC; a transport on Windows.
- **A Stream Deck plugin** against the control socket: the user's own to write
  ([cookbook/control-from-outside.md](cookbook/control-from-outside.md) step 7).
