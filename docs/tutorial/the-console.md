# The console

Every control in the Vix Mix window, what it does, and the keys that reach it. To look around
without touching your audio, run `vix-mix --fake`: the window with an example console (the one
in the picture) and simulated meters, which plays and records nothing. Under `--fake`, plugin
editors and Start at login are not available.

![The console with six channels, Monitor and Master](../design/prototype/egui-look-gate.png)

## The header

- **The menu button**, at the left: Preferences, and Rescan plugins.
- **The display**, in the middle: the sample rate, the buffer size PipeWire runs at (the
  quantum), the delay that buffer adds, and **DSP**, how much of each audio cycle the mixer
  and its plugins use. The bar is the average over a quarter of a second; the thin tick on it
  is the worst cycle of the last second or so. The figure turns red while that worst cycle is
  over 100 %, which is when you may hear clicks.
- **While plugins are being scanned**, a quiet line at the right says how far the scan has
  got. It goes when the scan ends.

Under the header, a **banner** appears when the audio needs you to do something: no output for
Monitor, Monitor's device unplugged, PipeWire gone. [When something is
wrong](troubleshooting.md) has each message.

## A channel strip

From the top:

- **The header**: a microphone icon for a hardware input or four squares for an app channel,
  the channel's name, and a dot, green for a hardware input or for an app channel with one of
  its apps playing. Click it for the channel's panel (below).
- **The chain**, the plugins the channel's sound runs through, top to bottom. **MON** and
  **MST** at its top choose whether Monitor and Master get the sound through the chain (lit)
  or as it came in (dark). Each plugin has a square that turns it off and on (filled while on;
  a plugin that is off has a faint name). Hover a plugin for its gear (open its window) and bin
  (remove it). **+ Add plugin** opens the plugin browser. A long chain scrolls.
- **Two faders** on stereo meters: the left one is the Monitor send, the right one the Master
  send, with the scale in decibels between them (+6 at the top, 0 just below it). The meters
  hold their peaks for a moment. Under each fader its level, struck through while muted.
- **Three buttons**: mute the Monitor send (headphones), link the two faders (the chain link),
  and mute the Master send (bars). Linked, moving one fader moves the other by the same amount.

## Monitor and Master

The two strips pinned at the right. Each has a chain of its own, which runs on the whole mix,
then one fader and a mute. Click a mix's name to pick the device it plays to: your headphones
for Monitor; for Master a device of its own or **No device**, because Master works as the
microphone other apps record, called **Vix Mix Master**, either way.

The **ear** on Master plays the Master mix through Monitor, so you hear exactly what other apps
record. Monitor's header shows an MST tag while it does.

## Adding and changing channels

**ADD CHANNEL**, the narrow column after the last channel, adds an **App channel** or a
**Hardware input**, up to eight channels. When there are more than fit, the channels scroll
sideways (the mouse wheel over them) and Monitor and Master stay put.

A channel's panel, from its name:

- **The name**, saved when the panel closes.
- **For an app channel**, a search field and the apps: "Playing now" first, then "Seen before".
  Tick an app to bring it into this channel. An app in another channel says so ("in Music"),
  and ticking it here moves it. An app is listed while it plays; once it stops, it stays listed
  if a channel names it or it played since Vix Mix started.
- **For a hardware channel**, the inputs the machine has; the one in use is marked "not
  connected" while it is unplugged.
- **Remove channel**, which you can undo for five seconds.

## Plugins

**The browser** opens from **+ Add plugin** with the search field ready: type part of a
plugin's name, its maker or its type, move with the arrow keys and press Enter to add it at the
bottom of the chain. With the search empty, the list at the left narrows it to Favorites
(star a plugin to add it there), Recent, all plugins, a type or a maker. **Failed** lists
plugin files the last scan could not read, with why; fix or remove them, then choose Rescan
plugins.

**A plugin's own window** opens with a double-click on it, its gear, or Enter. The plugin draws
it, so it looks as it does in any other host. Plugin windows need X11, which a Wayland session
provides through XWayland.

**Moving plugins**: drag one to another place in the chain, or onto any other strip, a mix's
included. Hold Ctrl (or Alt) as you drop to copy it instead, settings and all. Escape cancels
the drag.

A plugin drawn with an outlined square and a red name is not playing: its plugin is missing
from the machine or would not start, and the sound passes through it unchanged. Hover it for
why and what to do.

## Mouse and keys

| To | Do |
|---|---|
| Set a fader | Drag it; press anywhere on it to jump there. Hold Shift for fine moves |
| Set a fader to 0 dB | Double-click it |
| Nudge a fader | After pressing it, the arrow keys (Shift for finer steps); Home is the bottom, End the top |
| Turn a plugin off or on | Its square, or Space when it has the focus |
| Open a plugin's window | Double-click it, its gear, or Enter |
| Remove a plugin | Its bin, or Delete or Backspace |
| Move a plugin up or down its chain | Drag it, or Alt with Up or Down |
| Copy a plugin to another place | Hold Ctrl (or Alt) as you drop it |
| Move between controls | Tab and Shift+Tab; Enter or Space presses a button |
| Close a panel | Escape, Done, or a click outside it |

## Preferences

From the menu at the header's left:

- **Quantum**, the buffer size: 128, 256 or 512 samples. Vix Mix asks PipeWire for it, and
  PipeWire runs at what every app together needs. Smaller is less delay; larger gives the
  plugins more time each cycle, so fewer clicks. 256 is the default.
- **Plugin folders**: folders to scan beside the usual places (`~/.vst3`, yabridge's
  `~/.vst3/yabridge`, `/usr/lib/vst3`, `/usr/lib64/vst3`, `/usr/local/lib/vst3`), up to 16.
  Choose Rescan plugins after adding one.
- **Start at login**: Vix Mix starts with your desktop session. It is the desktop's own
  autostart entry, so the desktop's Autostart settings list it too.

## Undo

Removing a plugin or a channel shows a message at the bottom of the window with **Undo** for
five seconds. Undo puts it back where it was, with its settings, and a plugin keeps playing
from where it was (a reverb's tail included). Everything else is a click to change back.

## Where things are kept

- **Your setup**, saved half a second after each change: `~/.config/vix-mix/setup.ron`. It holds
  the channels, which apps go where, the devices, every fader and switch, and each plugin's
  settings.
- **What the plugin scan found**: `~/.config/vix-mix/plugins.ron`, so later starts only look at
  what changed.
- **In PipeWire**, while Vix Mix runs: a node per channel (`vix-mix.ch1.mic`), Monitor's output
  (`vix-mix.monitor-out`), and Master's microphone (`vix-mix.master`, shown as "Vix Mix
  Master"). `pw-link -l` and `pw-top` show them.

Only one Vix Mix runs at a time: starting it again brings the open window forward. Closing the
window quits it, and every app it routed goes back to the desktop's default output.
