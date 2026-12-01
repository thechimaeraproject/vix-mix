# Vix Mix

## What it is

A desktop audio mixer for Linux inspired by Elgato's Wave Link 2.0. Vix Mix allows for up to 8 inputs / channels of either virtual PipeWire endpoints or real hardware inputs.

![Vix Mix: six channels, each with a plugin chain and two faders, beside the Monitor and Master mixes](docs/design/prototype/egui-look-gate.png)

## Feature List

Vix Mix puts the sound of your desktop on one console:

- **Up to eight channels.** Each is a hardware input (a microphone, an interface's input) or a
  group of apps ticked from a list (Spotify and a browser together as "Music"). An app goes to
  its channel the moment it plays, every time it starts, and back to the default output when
  Vix Mix quits.
- **VST3 plugins on every channel AS WELL as the output (Monitor and Master) busses**, in a chain you reorder by dragging, even
  from one strip to another, each plugin with its own window and an off switch. Windows plugins are compatible via [yabridge](https://github.com/robbert-vdh/yabridge).
- **Two mixes.** **Monitor** is what you hear. **Master** corresponds to both the Vix Mix Master PipeWire endpoint as well as the optional set Master output hardware device. Each channel sends to both with a fader and a mute per
  send, and its MON and MST switches choose whether each mix gets the sound through the plugins
  or as it came in.
- **Saved as you go**, plugin settings included, with Undo for what you remove.
- **Control from outside**: every switch, fader and device can be read, changed and followed
  from a script, a hotkey or a Stream Deck integration. A full list of parameters can be found in [the control reference](docs/reference/control.md#addresses).

It speaks PipeWire's native API, with no JACK or PulseAudio layer in between, and is written in
Rust with an egui window.

## Contents

- [Install](#install)
- [Using Vix Mix](#using-vix-mix)
- [Control from scripts](#control-from-scripts)
- [Status and known limitations](#status-and-known-limitations)
- [Contributing](#start-here-contributing)
- [Building from source](#run-it-from-source)
- [Docs](#docs)
- [License](#license)

## Install

On Fedora, install the RPM from the latest build. GitHub only lets signed-in users download
build files, so you need the GitHub CLI and an account:

```bash
sudo dnf install gh
gh auth login
```

Then download the newest RPM and install it:

```bash
run="$(gh run list --repo thechimaeraproject/vix-mix --workflow linux-build.yml --branch master \
  --status success --limit 1 --json databaseId --jq '.[0].databaseId')"
gh run download "$run" --repo thechimaeraproject/vix-mix --name vix-mix-fedora-rpm
sudo dnf install ./vix-mix-*.rpm
```

Start Vix Mix from your app launcher.

On other distributions, use the tarball instead. [Install Vix Mix](docs/cookbook/install-on-fedora.md)
covers the tarball, updating and uninstalling.

## Using Vix Mix

- [Getting started](docs/tutorial/getting-started.md): set up your first mix in about ten minutes.
- [The console](docs/tutorial/the-console.md): every control, keyboard shortcut and setting.
- [Troubleshooting](docs/tutorial/troubleshooting.md): error messages, missing apps or plugins,
  crashes and logs.
- [Control Vix Mix from outside](docs/cookbook/control-from-outside.md): hotkeys, scripts and
  Stream Deck buttons.

## Control from scripts

While Vix Mix is running, `vix-mix ctl` can read, change and watch any fader, mute or output
device:

```bash
vix-mix ctl toggle /ch/mic/mute              # mute or unmute the mic in both mixes
vix-mix ctl set /ch/music/monitor/db -12     # set Music's Monitor fader to -12 dB
vix-mix ctl watch /ch/mic/mute               # print every change, for a status bar or a Stream Deck
```

It talks to Vix Mix over a Unix socket that only your user can reach. Nothing listens on the
network.

## Status and known limitations

Vix Mix is early software. It works and is in daily use on Fedora KDE, but expect rough edges.

- **Linux only.** Tested on Fedora KDE. The tarball should run on other distributions with
  PipeWire, but has had little testing there.
- **A crashing plugin takes Vix Mix down with it.** Plugins run inside the mixer's process.
  Your setup is saved as you go, so it comes back when you start Vix Mix again. Running plugins
  in separate processes is planned.
- **Plugin windows need X11.** On a Wayland desktop, Vix Mix runs through XWayland.
- **VST3 only.** No VST2, CLAP or LV2.
- **No releases yet.** The packages are build files from CI. GitHub keeps them for 30 days and
  only lets signed-in users download them.
- **Building from source needs access to a private repository.** See
  [Building from source](#run-it-from-source).

The [roadmap](docs/roadmap.md) lists what is built and what is planned.

## Start here (contributing)

- [Charter](docs/charter.md): what Vix Mix is for, and the design decisions with their reasons.
  Read it before changing a design.
- [Roadmap](docs/roadmap.md): what is built, what is next.
- [Build map](docs/build-map.md): how the work is split up, and the shared contracts between
  the crates.

To report a bug or suggest a feature, [open an issue](https://github.com/thechimaeraproject/vix-mix/issues).
Pull requests are welcome, but while the kit is private you cannot build Vix Mix without access
to it, and CI cannot build a pull request opened from a fork.

## Run it from source

Vix Mix uses Rust crates from the chimaeraproject kit, which is a private repository for now.
Cargo downloads them with your git credentials, so you can only build Vix Mix if your GitHub
account can read the kit.

The Rust version is pinned in `rust-toolchain.toml`. The system packages you need are in step 3
of [Install Vix Mix](docs/cookbook/install-on-fedora.md).

```bash
cargo run -p vix-mix -- --fake        # a demo console with no audio, safe to explore
cargo run -p vix-mix                  # the real mixer: it reroutes your desktop's apps while it runs
cargo install --path app --locked && packaging/linux/install.sh   # install it and add it to the launcher
```

To work on it, install the kit's tooling once with `npm install`, then:

```bash
dev check                             # format check, clippy, tests and the docs check
kit doctor                            # finds problems in your checkout and says how to fix each
```

## Docs

[docs/README.md](docs/README.md) lists every doc by type: tutorials and guides for using
Vix Mix, a reference for each crate, and the design records.

## License

Vix Mix is released under the [MIT License](LICENSE). The IBM Plex fonts bundled in the app are
under the SIL Open Font License ([OFL.txt](app/assets/fonts/OFL.txt)).

Vix Mix is not affiliated with or endorsed by Elgato or Steinberg. VST is a registered trademark
of Steinberg Media Technologies GmbH.
