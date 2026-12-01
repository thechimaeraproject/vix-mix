# Install Vix Mix

Vix Mix runs on Linux with PipeWire. It is developed and used daily on Fedora KDE, so this guide
is written for Fedora. The tarball also runs on other distributions, as long as they are at
least as new as Ubuntu's latest LTS.

Pick one way to install it:

| Your system | Install with |
|---|---|
| Fedora | The RPM (step 1) |
| Another distribution with PipeWire | The tarball (step 2) |
| Your GitHub account can read the kit's private repository | Build from source (step 3) |

Then start it (step 4).

**What it needs to run.** Fedora KDE has all of this by default:

- PipeWire and WirePlumber, running. Check with `systemctl --user status pipewire wireplumber`.
- `libpipewire-0.3` (Fedora's `pipewire-libs` package).
- A graphics driver with Vulkan or OpenGL: Mesa for AMD and Intel, and for NVIDIA the driver
  from RPM Fusion or Mesa's NVK.
- X11 or XWayland. Plugin windows only work with X11, which a Wayland desktop provides through
  XWayland.

**Why not Flatpak?** A sandboxed plugin host cannot load the plugins installed on your machine,
and yabridge does not work inside a sandbox. [The charter](../charter.md) has the full reasoning
under Decisions, Packaging.

**Your settings** (channels, plugins and their settings, devices) are stored in
`~/.config/vix-mix/`. Installing, updating and uninstalling never touch them.

## 1. Install the RPM (Fedora)

Every change merged to `master` builds a new RPM on GitHub. GitHub keeps these build files for
30 days and only lets signed-in users download them, so you need a GitHub account.

Install the GitHub CLI and sign in, once:

```bash
sudo dnf install gh
gh auth login
```

Download the newest RPM, check it, and install it:

```bash
run="$(gh run list --repo thechimaeraproject/vix-mix --workflow linux-build.yml --branch master \
  --status success --limit 1 --json databaseId --jq '.[0].databaseId')"
gh run download "$run" --repo thechimaeraproject/vix-mix --name vix-mix-fedora-rpm
sha256sum -c vix-mix-*.rpm.sha256
sudo dnf install ./vix-mix-*.rpm
```

You can also download it in a browser: open the repository's **Actions** tab, pick the newest
successful **linux-build** run, and download `vix-mix-fedora-rpm` under **Artifacts**. It is a
zip with the RPM and its `.sha256` inside.

- **Updating:** download a newer build the same way, then run
  `sudo dnf upgrade ./vix-mix-*.rpm`. Each build's version includes the time and the commit it
  was built from, so a newer build always upgrades an older one.
- **Older Fedora:** the RPM is built on the oldest Fedora release it supports, and installs on
  that release and every newer one. On an older Fedora, `dnf` refuses it. Use the tarball
  (step 2) instead.

The RPM installs the binary to `/usr/bin`, the desktop entry, icon and AppStream metadata under
`/usr/share`, and the licenses (Vix Mix's MIT license and the bundled fonts' OFL) to
`/usr/share/licenses/vix-mix/`.

## 2. Or install the tarball (other distributions)

Every merge also builds a tarball, on Ubuntu's latest LTS. It runs on any distribution at least
that new, current Fedora included. The same 30 days and sign-in apply.

```bash
run="$(gh run list --repo thechimaeraproject/vix-mix --workflow linux-build.yml --branch master \
  --status success --limit 1 --json databaseId --jq '.[0].databaseId')"
gh run download "$run" --repo thechimaeraproject/vix-mix --name vix-mix-linux-x86_64
sha256sum -c vix-mix-*-linux-x86_64.tar.gz.sha256
tar xzf vix-mix-*-linux-x86_64.tar.gz
vix-mix-*-linux-x86_64/install.sh
```

This installs Vix Mix for your user only, with the binary in `~/.local/bin`.

- **For every user on the machine**, install to `/usr/local` instead:
  `sudo vix-mix-*-linux-x86_64/install.sh --prefix /usr/local`.
- **Updating:** do the same with a newer tarball.
- **Not on your `PATH`?** The script tells you if the binary's folder is not on your `PATH`.
  The app launcher works anyway, because the desktop entry points at the binary by its full
  path.
- **Unusual install paths:** the script refuses a prefix containing `"`, `` ` ``, `$`, `\`, `%`,
  a tab or a newline, because the desktop entry cannot point at a path like that. Spaces are
  fine.

Where the files go. `<data>` is `~/.local/share` (or `$XDG_DATA_HOME` if set), or
`<prefix>/share` with `--prefix`:

| File | Installed to |
|---|---|
| `vix-mix` | `~/.local/bin/`, or `<prefix>/bin/` |
| The desktop entry, `org.chimaeraproject.vixmix.desktop` | `<data>/applications/` |
| The icon, `org.chimaeraproject.vixmix.svg` | `<data>/icons/hicolor/scalable/apps/` |
| The AppStream metadata, `org.chimaeraproject.vixmix.metainfo.xml` | `<data>/metainfo/` |
| `LICENSE` and the fonts' `OFL.txt` | `<data>/licenses/vix-mix/` |

## 3. Or build from source

**You need read access to the kit.** Vix Mix uses Rust crates from the chimaeraproject kit,
which Cargo downloads from the kit's GitHub repository with your git credentials. That
repository is private for now, so you can only build Vix Mix if your GitHub account can read
it. Otherwise, steps 1 and 2 install the same build.

**Build dependencies:**

```bash
sudo dnf install gcc clang-devel pipewire-devel pkgconf-pkg-config git gh
```

| Package | Why |
|---|---|
| `pipewire-devel` | PipeWire's headers, for the Rust bindings to PipeWire |
| `clang-devel` | libclang, which generates those bindings from the headers |
| `gcc` | The C compiler and the linker |
| `pkgconf-pkg-config` | `pkg-config`, which finds PipeWire's headers. Usually already installed. |
| `git` and `gh` | Cargo fetches the kit's crates through git, signed in with `gh` |

**Rust:** install rustup, then open a new shell. The first `cargo` command in the checkout
installs the Rust version the project pins in `rust-toolchain.toml`.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**The source:**

```bash
gh auth login
git clone https://github.com/thechimaeraproject/vix-mix && cd vix-mix
git ls-remote https://github.com/thechimaeraproject/chimaeraproject-kit HEAD
```

The last command checks that you can read the kit. It should print one line without asking for
a password.

- If it asks for a password, run `gh auth setup-git` so git uses your GitHub sign-in.
- If it says the repository is not found, your account cannot read the kit.

**Build and install:**

```bash
cargo install --path app --locked
packaging/linux/install.sh
```

The first command builds Vix Mix (several minutes the first time) and puts `vix-mix` in
`~/.cargo/bin`. The second adds it to your app launcher: it installs the desktop entry, icon,
metadata and licenses into `~/.local/share`, as in the table in step 2.

To update later, run `git pull`, then the same two commands.

### Build the packages yourself

The RPM, on Fedora:

```bash
sudo dnf install rpm-build rustup desktop-file-utils libappstream-glib
rustup-init -y        # skip this if you already have Rust
scripts/package/rpm.sh
```

This builds the commit you have checked out, without uncommitted changes, and writes
`target/package/vix-mix-<version>-1.<snapshot>.fc<N>.x86_64.rpm` and its `.sha256`. Install it
as in step 1. Pass `--release` to name it after the version alone. `./dev.sh rpm` runs the same
script, and the spec file is `packaging/linux/vix-mix.spec`.

The tarball, on any Linux machine:

```bash
scripts/package/linux-tarball.sh
```

This writes `target/package/vix-mix-<version>-linux-x86_64.tar.gz` and its `.sha256`. Install
it as in step 2. Extra arguments go to `cargo build`, like `--offline`.

- `./dev.sh package` runs the same script once `npm install` has set up the kit's tooling. That
  needs Node: `sudo dnf install nodejs npm`.
- The script refuses to run if the newest release in the AppStream metadata does not match the
  version in `Cargo.toml`, and tells you what to add.

## 4. Start Vix Mix

Open your app launcher and type "Vix Mix". It is also listed under **Multimedia**.

The window opens straight away. On the first start, Vix Mix scans your VST3 plugins in the
background, and the right side of the header shows its progress. Later starts only scan plugins
that are new or changed.

Vix Mix looks for plugins in:

- `~/.vst3`, including yabridge's `~/.vst3/yabridge`
- `/usr/lib/vst3`
- `/usr/lib64/vst3`, where Fedora's packages put them
- `/usr/local/lib/vst3`

You can add other folders in **Preferences**.

The first start also shows a banner asking for an output for Monitor.
[Getting started](../tutorial/getting-started.md) walks you through it, and through your first
mix.

Only one Vix Mix runs at a time. Starting it again brings the open window to the front.

## 5. Start it at login (optional)

In Vix Mix, open the menu (the button at the left of the header), choose **Preferences**, and
tick **Start at login**. Untick it to turn it off again.

This adds a standard autostart entry, `~/.config/autostart/org.chimaeraproject.vixmix.desktop`.
KDE's **System Settings → Autostart** lists the same entry as Vix Mix, and the two stay in sync:
removing it there unticks the box in Vix Mix.

If you log in right after logging out, the desktop may start Vix Mix before the display is
ready. Vix Mix then waits up to a minute for it before opening its window. If the display still
is not there, it exits and the journal says to start it from the launcher.

## 6. Uninstall

```bash
sudo dnf remove vix-mix                                               # the RPM (step 1)
vix-mix-*-linux-x86_64/install.sh --uninstall                         # the tarball (step 2)
packaging/linux/install.sh --uninstall && cargo uninstall vix-mix     # from source (step 3)
```

If you installed with `--prefix`, pass the same `--prefix` to `--uninstall`.

This removes the desktop entry, icon, metadata, licenses and, for the tarball, the binary. Two
things stay until you remove them yourself:

- Your settings, in `~/.config/vix-mix/`.
- The autostart entry from step 5. Untick **Start at login** before you uninstall, or delete it
  afterwards with `rm ~/.config/autostart/org.chimaeraproject.vixmix.desktop`. If it is left
  behind it does nothing, because the program it points to is gone.

## 7. How you know it worked

Check the desktop entry and the metadata. If the last two commands are missing, install them
with `sudo dnf install desktop-file-utils appstream`.

```bash
grep -E '^(Exec|TryExec)=' ~/.local/share/applications/org.chimaeraproject.vixmix.desktop
desktop-file-validate ~/.local/share/applications/org.chimaeraproject.vixmix.desktop
appstreamcli validate --no-net ~/.local/share/metainfo/org.chimaeraproject.vixmix.metainfo.xml
```

For the RPM, the files are under `/usr/share` instead, and `rpm -q vix-mix` shows the installed
build.

You should see:

- `Exec` and `TryExec` pointing at the installed `vix-mix`. For the tarball and a source
  install that is its full path, in double quotes for `Exec`. The RPM's entry just says
  `vix-mix`.
- No output from `desktop-file-validate`.
- `Validation was successful` at the end of the `appstreamcli` output.
- Vix Mix in KDE's launcher with its icon. Starting it opens a window titled "Vix Mix", and its
  task manager entry shows the same icon. The launch cursor stops bouncing once the window is
  up. A generic icon, or a cursor that keeps bouncing, is a bug:
  [report it](../tutorial/troubleshooting.md#report-a-problem).

If you turned on Start at login:

```bash
desktop-file-validate ~/.config/autostart/org.chimaeraproject.vixmix.desktop
systemctl --user status 'app-org.chimaeraproject.vixmix@autostart.service'
```

The first prints nothing. After your next login, the second says `active (running)` and the
Vix Mix window is open, even if you logged in right after logging out.
