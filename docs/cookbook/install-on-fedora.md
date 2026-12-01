# Install Vix Mix

Vix Mix runs on Linux with PipeWire. It is made on, and used every day on, Fedora KDE, so this
page is written for Fedora; the tarball also runs on other distributions at least as new as
Ubuntu's newest LTS. Pick one way to install, then start it (step 4):

| You have | Install with |
|---|---|
| Fedora | the RPM (step 1): `dnf` keeps track of it, for every user of the machine |
| Another distribution with PipeWire | the tarball (step 2), for you alone or for every user |
| Read access to the kit's repository | the source (step 3), to build it yourself |

It is a native install, not a Flatpak: a sandboxed VST3 host cannot load the plugins the
machine has, and yabridge does not work inside one ([the charter](../charter.md) § Decisions,
Packaging, and § Rejected).

**What it needs to run**, all of it Fedora KDE's default: PipeWire and WirePlumber running
(`systemctl --user status pipewire wireplumber`), `libpipewire-0.3` (Fedora's `pipewire-libs`),
a graphics driver with Vulkan or OpenGL (Mesa's for AMD and Intel; for NVIDIA the driver from
RPM Fusion or Mesa's NVK), and an X display, which a Wayland session gives through XWayland,
because a VST3 plugin's editor embeds only in an X11 window.

**Your setup** (channels, plugins and their settings, devices) lives in `~/.config/vix-mix/`.
Nothing on this page touches it: installing, updating and uninstalling all leave it as it is.

## 1. Install the RPM

Every merge to `master` builds the RPM in a Fedora container on GitHub
(`.github/workflows/linux-build.yml`), as the artifact `vix-mix-fedora-rpm`. GitHub keeps a
build's files for 30 days and asks you to sign in before it hands them over, so the download
needs a GitHub account. With the GitHub CLI (`sudo dnf install gh`, then `gh auth login` once):

```bash
run="$(gh run list --repo thechimaeraproject/vix-mix --workflow linux-build.yml --branch master \
  --status success --limit 1 --json databaseId --jq '.[0].databaseId')"
gh run download "$run" --repo thechimaeraproject/vix-mix --name vix-mix-fedora-rpm
sha256sum -c vix-mix-*.rpm.sha256
sudo dnf install ./vix-mix-*.rpm
```

Or in a browser: the repository's Actions tab, the newest successful "linux-build" run, and
`vix-mix-fedora-rpm` under its Artifacts, a zip that holds the RPM and its `.sha256`.

`dnf` brings what Vix Mix runs with (PipeWire's libraries, WirePlumber, the icon theme). The
RPM's release names the commit it was built from (`1.<UTC time>git<short id>`), so a newer build
upgrades an older one: download it the same way, then `sudo dnf upgrade ./vix-mix-*.rpm`. It is
built on the Fedora release `linux-build.yml` pins, the oldest it must install on, and installs
there and on every newer one; on an older Fedora, `dnf` refuses it for its glibc, and the
tarball (step 2) is the way.

The RPM puts the binary in `/usr/bin`, the desktop entry, the icon and the AppStream metadata
under `/usr/share`, and the licences (Vix Mix's MIT licence and the OFL of the fonts built into
the binary) in `/usr/share/licenses/vix-mix/`.

## 2. Or install the tarball

Every merge to `master` builds the tarball on GitHub too, on Ubuntu's newest LTS, as the
artifact `vix-mix-linux-x86_64` (the same 30 days, the same sign-in). The binary links glibc and
libpipewire dynamically, so it runs on a distribution at least as new as that one, Fedora's
current releases included:

```bash
run="$(gh run list --repo thechimaeraproject/vix-mix --workflow linux-build.yml --branch master \
  --status success --limit 1 --json databaseId --jq '.[0].databaseId')"
gh run download "$run" --repo thechimaeraproject/vix-mix --name vix-mix-linux-x86_64
sha256sum -c vix-mix-*-linux-x86_64.tar.gz.sha256
tar xzf vix-mix-*-linux-x86_64.tar.gz
vix-mix-*-linux-x86_64/install.sh
```

That installs for you alone, the binary in `~/.local/bin`. For every user of the machine,
`sudo vix-mix-<version>-linux-x86_64/install.sh --prefix /usr/local` instead. To update, do the
same with a newer tarball. When the binary's directory is not on `PATH` the script says so; the
launcher starts Vix Mix anyway. A prefix whose path holds `"`, `` ` ``, `$`, `\`, `%`, a tab or
a newline is refused before anything is written, because the desktop entry could not name the
binary there; any other character, spaces included, is fine.

What goes where. `<data>` is `~/.local/share` for an install for you alone (`$XDG_DATA_HOME`
when it is set), or `<prefix>/share` with `--prefix`:

| From | Installed as |
|---|---|
| the `vix-mix` binary | `<prefix>/bin/vix-mix` (`~/.local/bin` by default); `~/.cargo/bin/vix-mix` when built from source (step 3) |
| `packaging/linux/org.chimaeraproject.vixmix.desktop` | `<data>/applications/`, its `Exec` and `TryExec` the binary's absolute path |
| `packaging/linux/org.chimaeraproject.vixmix.svg` | `<data>/icons/hicolor/scalable/apps/` |
| `packaging/linux/org.chimaeraproject.vixmix.metainfo.xml` | `<data>/metainfo/` |
| `LICENSE`, Vix Mix's MIT licence, and `app/assets/fonts/OFL.txt`, the licence of the fonts built into the binary | `<data>/licenses/vix-mix/` |

`org.chimaeraproject.vixmix` is the one id the desktop entry, the icon and the AppStream
metadata share.

## 3. Or build it from source

**The kit's crates are private for now.** Vix Mix builds against the chimaeraproject kit's Rust
crates, which Cargo fetches from the kit's repository through git with your credentials
(`.cargo/config.toml`). That repository is not public yet, so a clone of this one builds only
for a GitHub account that can read it; without that access, steps 1 and 2 install the same
build.

**What the build needs:**

```bash
sudo dnf install gcc clang-devel pipewire-devel pkgconf-pkg-config git gh
```

- `pipewire-devel`: the headers and the pkg-config files of `libpipewire-0.3` and `libspa-0.2`,
  which the `pipewire-sys` and `libspa-sys` crates find through pkg-config and read with bindgen.
- `clang-devel`: `libclang`, which bindgen loads to read those headers; it brings `clang-libs`,
  which carries the compiler's own headers (`stddef.h`) bindgen needs.
- `gcc`: the C compiler the `libspa` crate builds a small shim with, and the linker Rust calls.
- `pkgconf-pkg-config`: `pkg-config` itself, usually installed already.
- `git` and `gh`: the kit's crates come through the git CLI, with the credentials
  `gh auth login` gives git.

The kit's VST3 host needs nothing at build time: it loads each plugin when the scan or the
setup asks for it.

**Rust**, then open a new shell; the first `cargo` command in the checkout installs the
toolchain `rust-toolchain.toml` pins:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**The source:**

```bash
gh auth login
git clone https://github.com/thechimaeraproject/vix-mix && cd vix-mix
git ls-remote https://github.com/thechimaeraproject/chimaeraproject-kit HEAD
```

The last command prints one line without asking for a password; if it asks, `gh auth login`
did not reach git (`gh auth setup-git` connects them), and if it says the repository is not
found, your account cannot read the kit.

**Install it with cargo:**

```bash
cargo install --path app --locked
packaging/linux/install.sh
```

The first is a release build (several minutes the first time) that puts `vix-mix` in
`~/.cargo/bin`, with the dependencies `Cargo.lock` names. The second installs the desktop
entry, the icon, the metadata and the licences into `~/.local/share` (the table in step 2) and
points the entry at that `vix-mix` by its absolute path, so the launcher starts it whatever the
desktop session's `PATH` is; it finds the binary on `PATH` or in `~/.cargo/bin`, and says to
run the first command when there is none. To update later: `git pull`, then the same two
commands.

**Or build the packages yourself**, in the checkout. The RPM, on Fedora:

```bash
sudo dnf install rpm-build rustup desktop-file-utils libappstream-glib
rustup-init -y        # rustup from Fedora's package; skip it if Rust is there
scripts/package/rpm.sh
```

It builds the commit checked out (not your uncommitted changes, which it says it leaves out),
from a source tarball with every crate vendored, so `rpmbuild` reads nothing from the network,
and writes `target/package/vix-mix-<version>-1.<snapshot>.fc<N>.x86_64.rpm` with its
`.sha256`; install it as in step 1. `--release` names it after the version alone;
`./dev.sh rpm` runs the same script. The spec is `packaging/linux/vix-mix.spec`.

The tarball, on any Linux machine:

```bash
scripts/package/linux-tarball.sh
```

It builds the release binary and writes `target/package/vix-mix-<version>-linux-x86_64.tar.gz`
with its `.sha256`, holding `bin/vix-mix`, the files of step 2's table under `share/`, and
`install.sh`; install it as in step 2. Arguments go to `cargo build` (`--offline`, say).
`./dev.sh package` runs the same script once `npm install` has put the kit's tooling in the
checkout (it needs Node: `sudo dnf install nodejs npm`). It refuses when the newest `<release>`
in the metadata does not name the workspace's version (`Cargo.toml`), and says what to add.

## 4. Start it

Open the application launcher and type "Vix Mix": the entry shows the icon, three channel
strips with their meters under blue faders, and sits under Multimedia. Start it.

The window opens at once. On a first start it scans the machine's VST3 plugins beside the
window, and a quiet line at the header's right says how far it has got; later starts describe
only the plugins that are new or changed. Vix Mix looks in `~/.vst3` (yabridge's
`~/.vst3/yabridge` included), `/usr/lib/vst3`, `/usr/lib64/vst3` (where Fedora's packages put
VST3 plugins) and `/usr/local/lib/vst3`; a folder anywhere else goes in Preferences.

A first start also shows a banner asking for an output for Monitor: Vix Mix does not guess
which device is your headphones. [Getting started](../tutorial/getting-started.md) picks it and
builds a first mix from there.

Only one Vix Mix runs at a time: starting it again while it runs brings the open window
forward.

## 5. Start it at login

In Vix Mix, open the menu (the button at the header's left), then Preferences, and tick
**Start at login** under Login. It writes the desktop's standard autostart entry,
`~/.config/autostart/org.chimaeraproject.vixmix.desktop` (under `$XDG_CONFIG_HOME` when that
is set), which starts this `vix-mix` by its absolute path; untick it and the entry is removed.
It is the same entry Plasma's own settings keep: System Settings → Autostart lists it as Vix
Mix, an entry you added there shows the switch ticked, and removing it there unticks it. Each
login, systemd runs it as the unit `app-org.chimaeraproject.vixmix@autostart.service`.

A login right after a logout can start the autostart entries before the desktop has a display.
Vix Mix then waits for the display, up to a minute, and opens its window when it comes; the
journal says so (`journalctl --user -u 'app-org.chimaeraproject.vixmix@autostart.service'`:
"no display yet … waiting", then "the session's display is up"). If a minute passes with no
display it exits and says to start it from the launcher.

## 6. Uninstall

```bash
sudo dnf remove vix-mix                                               # the RPM (step 1)
vix-mix-<version>-linux-x86_64/install.sh --uninstall                 # the tarball (step 2)
packaging/linux/install.sh --uninstall && cargo uninstall vix-mix     # from source (step 3)
```

Give `--uninstall` the same `--prefix` the install had. It removes the desktop entry, the
icon, the metadata, the licences and, for the tarball, the binary. `~/.config/vix-mix/` stays
until you delete it, and so does the autostart entry of step 5: untick Start at login first,
or `rm ~/.config/autostart/org.chimaeraproject.vixmix.desktop` after. Left behind, it starts
nothing, because its `TryExec` names a program that is gone.

## 7. How you know it worked

```bash
grep -E '^(Exec|TryExec)=' ~/.local/share/applications/org.chimaeraproject.vixmix.desktop
desktop-file-validate ~/.local/share/applications/org.chimaeraproject.vixmix.desktop
appstreamcli validate --no-net ~/.local/share/metainfo/org.chimaeraproject.vixmix.metainfo.xml
```

(`sudo dnf install desktop-file-utils appstream` if the last two are missing.) For the RPM the
files are under `/usr/share` instead, and `rpm -q vix-mix` names the build installed. `Exec`
names the installed `vix-mix` by its absolute path in double quotes and `TryExec` by the same
path bare (the RPM's both name `vix-mix` bare), `desktop-file-validate` prints nothing, and
`appstreamcli` ends with `Validation was successful`. In KDE, the launcher lists Vix Mix with
its icon, and starting it opens the window titled "Vix Mix". While it runs, its entry in the
task manager shows the same icon, and the launch cursor stops bouncing once the window is up;
a generic icon or a cursor that bounces on until Plasma gives up is
[handoff 09](../handoffs/09-round-1-fixes.md)'s item 9.

With Start at login ticked (step 5):

```bash
desktop-file-validate ~/.config/autostart/org.chimaeraproject.vixmix.desktop
systemctl --user status 'app-org.chimaeraproject.vixmix@autostart.service'
```

The first prints nothing. After the next login the second says `active (running)` and the
window is up, however soon after a logout the login came.
