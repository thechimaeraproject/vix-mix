# Troubleshooting

What the messages in the window mean, and what to do when a sound, an app or a plugin is not
where you expect it. If nothing here helps, [report a problem](#report-a-problem).

## Banner messages

The banner under the header appears when the audio needs something from you.

### "The mixer is stopped …" or "No mix plays to a device …"

Monitor has no output device yet. This is normal on the first start. Click **Monitor** and pick
your headphones.

### "Monitor's output device "…" is not there …"

Monitor's device is unplugged or switched off. Plug it back in and Vix Mix uses it again
automatically, or pick another output in Monitor's panel.

### "PipeWire went away: reconnecting …"

The sound server stopped. Vix Mix reconnects as soon as it is back. If the banner does not go
away, check PipeWire and restart it:

```bash
systemctl --user status pipewire wireplumber
systemctl --user restart pipewire wireplumber
```

## An app does not play through its channel

- **Is it ticked in that channel?** An app can only be in one channel, and ticking it in
  another channel moves it. The panel shows "in Music" (or another channel's name) next to an
  app that is in a different channel.
- **Is it in the list at all?** Apps are listed while they play. Play something in the app,
  then open the channel's panel.
- **Did the app just update?** Vix Mix recognizes an app by its app ID, its program name and
  its display name, because browsers, Electron apps and Flatpaks report these differently. If
  an app stops arriving after an update, tick it again in its channel's panel.
- **Check the links.** `pw-link -l` lists every PipeWire link. A routed app is linked to its
  channel's node, like `vix-mix.ch3.music`.

## A plugin is missing from the browser

- **Has the scan finished?** On the first start, and after **Rescan plugins**, the header (or
  the browser's footer) shows the scan's progress. New plugins appear once it finishes.
- **Is it in a folder Vix Mix scans?** Vix Mix looks in `~/.vst3`, `/usr/lib/vst3`,
  `/usr/lib64/vst3` and `/usr/local/lib/vst3`. Add other folders in **Preferences**, then
  choose **Rescan plugins**.
- **Is it a Windows plugin?** Bridge it with yabridge: `yabridgectl add <folder>`, then
  `yabridgectl sync`. It then shows up in `~/.vst3/yabridge`, which Vix Mix scans.
- **Is it under Failed?** The browser's **Failed** list shows each plugin file the scan could
  not load, and why. A common cause is a bridged Windows plugin that cannot reach its license
  service. Fix the problem, then choose **Rescan plugins**. Each plugin is loaded in its own
  process during the scan, so one that crashes or hangs (it is stopped after a minute) does not
  affect the others.
- **Is it VST3?** Vix Mix only supports VST3. Not VST2, CLAP, LV2 or LADSPA.

## A plugin in a chain is red

A red name with an outlined square means the plugin is not running. Sound passes through that
slot unchanged. Hover over it to see why.

Usually the plugin was uninstalled or moved. Install it again (or add its folder in
Preferences) and choose **Rescan plugins**. The plugin starts again with the settings it had.

## A plugin's window does not open

Plugin windows only work with X11. On Wayland, Vix Mix runs through XWayland, which KDE and
GNOME provide. Without XWayland, a message at the bottom of the window says the window cannot
open. Some plugins have no window at all, and Vix Mix tells you that too.

## Vix Mix closed by itself

Plugins run inside Vix Mix's process, so a plugin that crashes takes Vix Mix down with it. One
known case is a bridged Windows plugin that hits an error while it processes audio.

Your setup is saved as you go, so start Vix Mix again and everything comes back. If it keeps
happening, turn off or remove the plugin you suspect.

To dig deeper, `coredumpctl list vix-mix` lists the crashes, and [the log](#the-log) shows what
Vix Mix was doing.

## Clicks, crackles or dropouts

- **Watch the DSP number in the header.** It turns red when an audio cycle took longer than it
  had, which means a dropout. Heavy plugins, lots of plugins, or a busy machine are the usual
  causes.
- **Raise the quantum to 512** in **Preferences**. Each cycle gets twice the default time, at
  the cost of a few milliseconds more latency.
- **Check `pw-top`.** It shows each node's quantum and its ERR count, which goes up with every
  dropout.

## Starting Vix Mix does nothing

Only one Vix Mix runs at a time, and starting it again brings the open window to the front. If
no window appears, Vix Mix may be running with its window hidden or on another desktop:

- `vix-mix ctl raise` asks it to come to the front.
- `pgrep -a vix-mix` shows whether it is running.

Right after you log out and back in, a Vix Mix that starts at login can wait up to a minute for
the desktop's display before its window opens.

## The log

When started from the launcher or at login, Vix Mix logs to the systemd journal:

```bash
journalctl --user -u 'app-org.chimaeraproject.vixmix@*' --since today
```

When started from a terminal, it logs there. For more detail, run `RUST_LOG=debug vix-mix`.
Quit the running Vix Mix first, or the new one only brings the old window forward.

## Start from a clean setup

Close Vix Mix and move your setup file aside. The next start is then a first start:

```bash
mv ~/.config/vix-mix/setup.ron ~/vix-mix-setup.ron.bak
```

To go back, close Vix Mix and move the file back.

`plugins.ron`, next to it, only holds the plugin scan results. Deleting it makes the next start
scan every plugin again.

## Report a problem

Open an issue at <https://github.com/thechimaeraproject/vix-mix/issues>. Include:

- What you did, what happened, and what you expected
- Your build: `rpm -q vix-mix`, or the tarball's file name
- Your distribution
- The log lines from around the time it happened
