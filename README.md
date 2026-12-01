# Vix Mix

A desktop audio mixer for Linux in the manner of Elgato's Wave Link: your microphones and your
apps on channels, a chain of VST3 plugins on each, and two mixes, one for your headphones and
one for everyone else.

![Vix Mix: six channels, each with a plugin chain and two faders, beside the Monitor and Master mixes](docs/design/prototype/egui-look-gate.png)

## What it is

Vix Mix puts the sound of your desktop on one console:

- **Up to eight channels.** Each is a hardware input (a microphone, an interface's input) or a
  group of apps ticked from a list (Spotify and a browser together as "Music"). An app goes to
  its channel the moment it plays, every time it starts, and back to the default output when
  Vix Mix quits.
- **VST3 plugins on every channel and on both mixes**, in a chain you reorder by dragging, even
  from one strip to another, each plugin with its own window and an off switch. Windows plugins
  work through [yabridge](https://github.com/robbert-vdh/yabridge).
- **Two mixes.** **Monitor** is what you hear. **Master** is what everyone else hears: every
  app sees it as a microphone called "Vix Mix Master", for Discord, OBS or a recorder, and it
  can play to a device of its own too. Each channel sends to both with a fader and a mute per
  send, and its MON and MST switches choose whether each mix gets the sound through the plugins
  or as it came in.
- **Hear what they hear**: one button plays Master through your headphones.
- **Saved as you go**, plugin settings included, with Undo for what you remove.
- **Control from outside**: every switch, fader and device can be read, changed and followed
  from a script, a hotkey or a Stream Deck app through `vix-mix ctl`.

It speaks PipeWire's native API, with no JACK or PulseAudio layer in between, and is written in
Rust with an egui window.

## Status

**Early, and in daily use.** The person who builds Vix Mix runs it all day on Fedora KDE, and
everything above is built; the tests run on every change, against a headless PipeWire on
Linux. It is young software, so expect rough edges:

- **Linux only, tested on Fedora KDE.** The tarball runs on other distributions with PipeWire
  but has seen far less use there. Windows builds the window with no audio, for development
  only.
- **Plugins run inside the mixer's process**, so a plugin that crashes takes Vix Mix with it.
  Your setup is saved as you go and comes back when you start it again. Plugins in processes of
  their own are planned.
- **Plugin windows need X11**; under a Wayland session Vix Mix runs through XWayland.
- **VST3 only**: no VST2, CLAP or LV2.
- **The prebuilt packages are GitHub build artifacts** for now, kept 30 days and downloaded with
  a GitHub account.
- **Building from source needs the kit's crates, which are private for now** ([Run it](#run-it)).

[The roadmap](docs/roadmap.md) says what is built, what is next and what is only named.

## Start here

**Using Vix Mix**

1. [Install Vix Mix](docs/cookbook/install-on-fedora.md): the RPM on Fedora, the tarball on
   another distribution, or from source.
2. [Getting started](docs/tutorial/getting-started.md): your first mix, in about ten minutes.
3. [The console](docs/tutorial/the-console.md): every control, the keys, the plugin browser and
   the preferences.
4. [When something is wrong](docs/tutorial/troubleshooting.md): the banner's messages, missing
   apps and plugins, crashes, the log.
5. [Control Vix Mix from outside](docs/cookbook/control-from-outside.md): hotkeys, scripts and
   your own Stream Deck buttons.

**Working on Vix Mix**

1. [The charter](docs/charter.md): what it is for, the decisions taken with their reasons, what
   was rejected and what is open.
2. [The roadmap](docs/roadmap.md): what is built, what is next, what is only named.
3. [The build map](docs/build-map.md): the work split into lanes, the shared contracts between
   the crates and how a change to them is agreed.
4. [CLAUDE.md](CLAUDE.md): the rules every crate obeys, the layout and the commands, for people
   and coding agents alike.

## Run it

**Install it.** On Fedora, download the RPM the newest build made (GitHub asks for a signed-in
account: `sudo dnf install gh`, then `gh auth login`) and install it:

```bash
run="$(gh run list --repo thechimaeraproject/vix-mix --workflow linux-build.yml --branch master \
  --status success --limit 1 --json databaseId --jq '.[0].databaseId')"
gh run download "$run" --repo thechimaeraproject/vix-mix --name vix-mix-fedora-rpm
sudo dnf install ./vix-mix-*.rpm
```

Then start Vix Mix from the application launcher, and follow
[Getting started](docs/tutorial/getting-started.md). The tarball for other distributions,
checking the download, updating and uninstalling are in
[Install Vix Mix](docs/cookbook/install-on-fedora.md).

**Build it from source.** Vix Mix builds against the chimaeraproject kit's Rust crates (the
VST3 host, the processor contract, the meters), which Cargo fetches from the kit's repository
with your git credentials. That repository is private for now, so a build needs a
GitHub account that can read it. Rust is pinned by `rust-toolchain.toml`; the system packages
the build needs are in [the install guide](docs/cookbook/install-on-fedora.md), step 3.

```bash
cargo run -p vix-mix                  # the mixer, on PipeWire: it routes the desktop's apps while it runs
cargo run -p vix-mix -- --fake        # an example console and no audio: try the window safely
cargo install --path app --locked && packaging/linux/install.sh   # install it, in the launcher
```

**Work on it.** Node is here only for the kit's tooling (`npm install` once):

```bash
npm install                           # the kit's tooling: dev, the git hooks, kit-check-docs
dev check                             # every gate: cargo fmt --check, clippy, test, kit-check-docs
kit doctor                            # what is off in this checkout, and the fix for each
```

Changes go through a pull request; [CLAUDE.md](CLAUDE.md) § Git workflow says how.

## Control it from outside

While Vix Mix runs, another program of yours can read, change and follow every switch and
fader, and the device each mix plays to:

```bash
vix-mix ctl toggle /ch/mic/mute              # a mute on a hotkey
vix-mix ctl set /ch/music/monitor/db -12     # a level from a script
vix-mix ctl watch /ch/mic/mute               # print every change, for a status bar or a deck
```

It is a Unix socket only your own programs can reach; nothing listens on the network.
[Control Vix Mix from outside](docs/cookbook/control-from-outside.md) is the how, and
[the control reference](docs/reference/control.md) lists every address.

## Docs

[docs/README.md](docs/README.md) is the index. It sorts every doc by kind, and says how far to
trust each: tutorials and the cookbook for using Vix Mix, then the references, one per crate,
and the records of how it was built.

## Licence

Vix Mix is released under the [MIT licence](LICENSE). The IBM Plex fonts built into its window
are under the SIL Open Font License ([app/assets/fonts/OFL.txt](app/assets/fonts/OFL.txt)).

Vix Mix is not affiliated with or endorsed by Elgato or Steinberg. VST is a registered
trademark of Steinberg Media Technologies GmbH.
