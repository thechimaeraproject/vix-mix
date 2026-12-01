# Vix Mix docs

**Using Vix Mix?**

1. [Install Vix Mix](cookbook/install-on-fedora.md)
2. [Getting started](tutorial/getting-started.md): set up your first mix.
3. [The console](tutorial/the-console.md): every control, keyboard shortcut and setting.
4. [Troubleshooting](tutorial/troubleshooting.md): banner messages and common problems.
5. [Control Vix Mix from outside](cookbook/control-from-outside.md): hotkeys, scripts and
   Stream Deck buttons.

**Working on Vix Mix?** Read [the charter](charter.md) before a design decision, then
[the roadmap](roadmap.md) and [the build map](build-map.md); the references below say what each
crate does today.

Every doc belongs to one class, and the class says how much to trust it:

| Class | Where | What it is | Trust |
|---|---|---|---|
| **Start here** | `charter.md`, `build-map.md`, `roadmap.md` | The premise and the settled decisions, the plan of record for the lanes, and the status. | The charter is a decision, not an edit; the build map and the roadmap are true as of their date and are updated in the commit that changes them. |
| **Reference** | `reference/` | What one crate (or the app) does and requires today. Each owns the source files it explains, on an `Owns:` line, and the references together partition `crates/*` and `app`. | Code depends on it; keep it exact. |
| **Cookbook** | `cookbook/` | A numbered procedure for one task, ending in *How you know it worked*: installing, controlling from outside, and the procedures the build and its tests use. | Follow it literally; if a step is wrong, fix the doc in the same commit. |
| **Tutorial** | `tutorial/` | For people who use Vix Mix: a first mix, the console's every control, what to do when something is wrong. Written for a reader who has never seen the code. | True of the build the repository makes today; a change that moves a control or a message fixes the tutorial in the same commit. |
| **Record** | `design/`, `handoffs/`, the `kit-*.md` adoption records | What was decided and why — the product design, one lane of work, what was taken from the kit — and its acceptance evidence once shipped. | History once shipped, intention before; the first paragraph says which. Never an API reference; the reference it produced is. |
| **Postmortem** | `postmortem/` (none yet) | A shipped bug or a retired idea, kept for the lesson. Numbered, immutable. | History, not guidance. |

**Maintenance rules.** When a doc and the code disagree, one of them is fixed in the same
commit — no dead notes. A reference names the exact check, type or behaviour, never a metaphor
for it. A cookbook's last step is always *How you know it worked*. A handoff's first line is its
status. `kit-check-docs` (`./dev.sh check-docs`, inside `./dev.sh check`) holds this index and every doc
in it to
[the kit's standard](https://github.com/thechimaeraproject/chimaeraproject-kit/blob/master/handbook/reference/docs.md)
on every push and in CI.

## Start here

- [build-map.md](build-map.md) — the plan of record: the lanes and their waves, a
  worktree per lane, the conflict rules, the shared contracts and how a change to them is
  requested, how to run a lane.
- [charter.md](charter.md) — what Vix Mix is for, the decisions settled on 2026-11-03 with
  their reasons, what was rejected, what is still open.
- [roadmap.md](roadmap.md) — what is built, what is next, what the docs name that nobody has
  built.

## Reference

- [reference/app.md](reference/app.md) — the `vix-mix` window: the winit and egui-wgpu shell,
  pacing, the look, every gesture and the command it sends, the popovers, the plugin browser,
  toasts and Undo, editor windows, what the window needs from the host.
- [reference/control.md](reference/control.md) — the control from outside: one request a
  line, an address for every switch and fader of the console, what a write sends and what a
  follower is told, the service's bounded queues, the Unix socket one mixer holds and its
  client.
- [reference/engine.md](reference/engine.md) — the realtime graph: the prepared graph and its
  acknowledged handoff, the allocation-free tick, meters, stats, the null backend.
- [reference/host.md](reference/host.md) — the orchestrator: the `Host` trait the window
  drives, `RealHost`'s boot, routing, autosave, undo and shutdown order, `FakeHost`'s example
  console and simulated meters.
- [reference/model.md](reference/model.md) — the setup as data: the types, the commands and
  their validation, the fader taper, `setup.ron`, the engine snapshot.
- [reference/pipewire.md](reference/pipewire.md) — the Linux backend's contract: the config,
  the events, the graph, `Backend`'s signatures, the node names; built by handoff 03.
- [reference/plugins.md](reference/plugins.md) — the catalog and its search, the rack that
  lends instances to chains, instances on the UI thread, editor sessions.

## Cookbook

- [cookbook/by-hand-pass.md](cookbook/by-hand-pass.md) — the first real test on Fedora: the Wave
  Link scene on real devices and apps, checked by ear and with PipeWire's tools, the latency
  measured.
- [cookbook/control-from-outside.md](cookbook/control-from-outside.md) — a mute on a key, an
  output switched, a value followed from a script, a controller's own connection: `vix-mix ctl`, the socket
  under it, and what a program that speaks to it has to know.
- [cookbook/install-on-fedora.md](cookbook/install-on-fedora.md) — install Vix Mix: the RPM
  on Fedora, the tarball on other distributions, or from source; starting it, starting it at
  login, and uninstalling.
- [cookbook/run-headless-pipewire.md](cookbook/run-headless-pipewire.md) — a PipeWire and
  WirePlumber daemon with a null sink and a null source in CI, WSL2, a VM or a container, and
  the backend's tests against it.

## Tutorial

- [tutorial/getting-started.md](tutorial/getting-started.md) — set up your first mix: your
  headphones, your mic with a plugin, a channel for music, and Master as a microphone for
  Discord or OBS.
- [tutorial/the-console.md](tutorial/the-console.md) — every control in the window, keyboard
  shortcuts, the plugin browser, preferences, and where your settings are stored.
- [tutorial/troubleshooting.md](tutorial/troubleshooting.md) — banner messages, apps that do
  not reach their channel, missing or red plugins, clicks, crashes, logs, and reporting a
  problem.

## Record

### Adoption

- [kit-audio-io.md](kit-audio-io.md) — the kit's `chimaeraproject-audio-io`, without its
  device layer: the engine's meter bank and its counters.
- [kit-audio.md](kit-audio.md) — the kit's `chimaeraproject-param` and
  `chimaeraproject-audio-processor`: the processor contract and the strip maths since the
  bootstrap, the chain since handoff 02, and why instances are shared between graphs.
- [kit-cli.md](kit-cli.md) — the kit CLI: what `kit.repo.json` declares, the `dev` registry of
  cargo gates, the hooks and the Claude Code guard, the PR-only CI on two legs, the ruleset.
- [kit-egui-audio.md](kit-egui-audio.md) — the kit's `chimaeraproject-egui-audio`: the
  console's meter faders, their scale, peak hold and the taper trait they read through.
- [kit-fs.md](kit-fs.md) — the kit's `chimaeraproject-fs`: atomic writes, tolerant loads and
  the per-user directory with its profiles, under `setup.ron` and `plugins.ron`.
- [kit-vst3.md](kit-vst3.md) — the kit's `chimaeraproject-vst3-host`: scanning, instances,
  the lending pattern, the edit path and editors; adopted by handoff 04.

### Design

- [design/what-it-is.md](design/what-it-is.md) — the product definition (2026-11-02): Wave
  Link parity, channels, plugins, sends and mixes, app routing on PipeWire, the v1 scope; with
  the prototype the window is built to.

### Handoffs

- [handoffs/00-bootstrap.md](handoffs/00-bootstrap.md) — the workspace, the shared contracts as
  compiling skeletons, the kit adoption, the docs, CI on two legs.
- [handoffs/01-model.md](handoffs/01-model.md) — `vixmix-model`: the setup as data, commands
  with `Applied`, the taper, RON persistence, the engine snapshot.
- [handoffs/02-engine.md](handoffs/02-engine.md) — `vixmix-engine`: the realtime graph with
  chains, the acknowledged handoff, nothing allocated on the tick.
- [handoffs/03-pipewire-backend.md](handoffs/03-pipewire-backend.md) — `vixmix-pipewire`: the
  mixer as a PipeWire client, the tick on the data thread, routing, reconnect.
- [handoffs/04-plugins.md](handoffs/04-plugins.md) — `vixmix-plugins`: catalog, instances,
  the rack, state, editor sessions over the kit's VST3 host.
- [handoffs/05-app.md](handoffs/05-app.md) — the window: the look gate first, then the console
  exactly as prototype v5.
- [handoffs/06-host-and-integration.md](handoffs/06-host-and-integration.md) — `vixmix-host`:
  one process that boots, routes, mixes, saves and shuts down in order.
- [handoffs/07-kit-lifts.md](handoffs/07-kit-lifts.md) — `audio-io` and `egui-audio` lifted into
  the kit, and taken back by Vix and Vix Mix.
- [handoffs/08-packaging-and-first-real-test.md](handoffs/08-packaging-and-first-real-test.md) —
  the desktop entry and metainfo, an install path, Flatpak investigated, the first by-hand
  pass on Fedora.
- [handoffs/09-round-1-fixes.md](handoffs/09-round-1-fixes.md) — what the first by-hand pass on
  Fedora finds, fixed; seeded with the fifteen items the earlier lanes left open for it.
- [handoffs/10-control-socket.md](handoffs/10-control-socket.md) — the console read, written
  and followed by other programs: a Unix socket that speaks address lines, and `vix-mix ctl`.
- [handoffs/11-control-devices.md](handoffs/11-control-devices.md) — devices over the control
  socket: a mix's output and a hardware channel's input set from outside, the machine's
  devices listed.
