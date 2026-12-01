# When something is wrong

What the window's messages mean, and what to do when a sound, an app or a plugin is not where
you expect it. If none of this helps, [report it](#report-a-problem).

## The banner

The banner under the header says what the audio needs from you.

- **"The mixer is stopped: no output stream runs; pick an output device for Monitor"** and
  **"No mix plays to a device, so the mixer runs only while an app records "Vix Mix Master" …"**:
  Monitor has no output yet, which is how a first start begins. Click Monitor's name and pick
  your headphones.
- **"Monitor's output device "…" is not there …"**: the device Monitor plays to is unplugged or
  switched off. Plug it in and Vix Mix takes it back by itself, or pick another output in
  Monitor's panel.
- **"PipeWire went away: reconnecting …"**: the sound server stopped. Vix Mix reconnects as soon
  as it is back. If the banner stays, `systemctl --user status pipewire wireplumber` says why,
  and `systemctl --user restart pipewire wireplumber` starts them again.

## An app does not reach its channel

- **Is it ticked in that channel?** An app is in one channel at a time; ticking it in another
  moves it. The channel's panel shows "in <channel>" beside an app another channel has.
- **Is it in the list at all?** An app is listed while it plays. Play something in it, then
  open the panel.
- **What PipeWire did**: `pw-link -l` lists every link; a routed app is linked to its channel's
  node (`vix-mix.ch3.music`). Vix Mix knows an app by its app id, its program and its name, and
  matches them in that order, because browsers, Electron apps and Flatpaks report these
  differently. If an app stops arriving after an update, tick it again in its channel's panel.

## A plugin is missing from the browser

- **Has the scan finished?** On a first start, and after Rescan plugins, the header (or the
  browser's footer) says how far it has got. The browser lists what the scan found when it ends.
- **Is it in a folder Vix Mix looks in?** It looks in `~/.vst3`, `/usr/lib/vst3`,
  `/usr/lib64/vst3` and `/usr/local/lib/vst3`. Add any other folder in Preferences, then choose
  Rescan plugins from the menu.
- **Is it a Windows plugin?** Bridge it with yabridge (`yabridgectl add <the folder>`, then
  `yabridgectl sync`); it then appears in `~/.vst3/yabridge`, where Vix Mix looks.
- **Is it under Failed?** The browser's Failed list shows each plugin file the scan could not
  read, and why. A bridged Windows plugin that cannot reach its licence service is the usual one.
  Fix it, then Rescan plugins tries it again. Each plugin file is read in a process of its own,
  so one that crashes or hangs (it is stopped after a minute) fails alone.
- **Is it VST3?** Vix Mix hosts VST3 only: not VST2, CLAP, LV2 or LADSPA.

## A plugin in a chain is red

Its square is outlined and its name red: the plugin is not playing, and the sound passes
through that slot unchanged. Hover it for why. Usually the plugin is no longer installed, or
was moved; install it again (or add its folder) and choose Rescan plugins, and the slot plays
again with the settings it had.

## A plugin's window does not open

Plugin windows embed only in X11 windows. Under a Wayland session Vix Mix runs through
XWayland, which KDE and GNOME provide; without it, the message at the bottom of the window says
the editor cannot open. A plugin with no window of its own says so too.

## Vix Mix closed by itself

Plugins run inside Vix Mix's own process, so a plugin that crashes takes the mixer with it. A
known case is a bridged plugin that throws an error while it processes sound. Your setup is
saved as you go, so start Vix Mix again and it comes back as it was. If it happens again, turn
the plugin you suspect off, or remove it. `coredumpctl list vix-mix` lists the crashes, and the
log (below) shows what the mixer was doing.

## Clicks, crackles or dropouts

- Watch the DSP figure in the header. It turns red when a cycle took longer than it had, which
  is a dropout. Heavy plugins, many of them, or a busy machine are the usual causes.
- Raise the quantum in Preferences to 512: each cycle gets twice the time, at the cost of a few
  milliseconds more delay.
- `pw-top` shows each node's quantum and its ERR count, which rises with every dropout.

## Starting it does nothing

Only one Vix Mix runs at a time, and starting it again brings the open window forward. If no
window comes, a Vix Mix may be running with its window hidden or on another desktop:
`vix-mix ctl raise` asks it to come forward, and `pgrep -a vix-mix` shows it.

Right after a logout, an autostarted Vix Mix waits up to a minute for the desktop's display
before it opens its window.

## The log

Started from the launcher or at login, Vix Mix logs to the journal:

```bash
journalctl --user -u 'app-org.chimaeraproject.vixmix@*' --since today
```

Started from a terminal, it logs there; `RUST_LOG=debug vix-mix` says more. Quit the running
one first, or the new start only brings it forward.

## Start from a clean setup

Close Vix Mix and move your setup aside; the next start is a first start:

```bash
mv ~/.config/vix-mix/setup.ron ~/vix-mix-setup.ron.bak
```

Move it back, with Vix Mix closed, to return to it. `plugins.ron` beside it is only what the
plugin scan found; deleting it makes the next start scan every plugin again.

## Report a problem

Open an issue at <https://github.com/thechimaeraproject/vix-mix/issues> with what you did, what
you saw and what you expected, the build you run (`rpm -q vix-mix`, or the tarball's name), your
distribution, and the log's lines from around the time.
