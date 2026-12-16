# The console

A tour of every control in the Vix Mix window.

To explore without touching your audio, run `vix-mix --fake`. It opens the window with an
example console (the one in the picture) and fake meters, and plays and records nothing.
Plugin windows and Start at login do not work in this mode.

![The console with six channels, Monitor and Master](../design/prototype/egui-look-gate.png)

## The header

| Part | What it shows |
|---|---|
| Menu button, on the left | **Preferences** and **Rescan plugins** |
| Display, in the middle | The sample rate, the buffer size (quantum), the latency it adds, and the DSP load |
| Scan progress, on the right | How far the plugin scan has got. Only shown while a scan runs. |

**DSP** is how much of each audio cycle the mixer and its plugins use. The bar is the average
over the last quarter second. The thin tick on it is the slowest cycle in the last second or so.
The number turns red when that cycle went over 100 %, which is when you may hear clicks.

A **banner** appears under the header when the audio needs your attention: Monitor has no
output, Monitor's device is unplugged, or PipeWire stopped. [Troubleshooting](troubleshooting.md)
explains each message.

## Channel strips

From top to bottom:

- **Header.** An icon (a microphone for a hardware input, four squares for an app channel), the
  channel's name, and a dot. The dot is green for a hardware input, and for an app channel
  while one of its apps is playing. Click the name to open the channel's settings.
- **Plugin chain.** The plugins the channel's sound runs through, top to bottom.
  - **MON** and **MST** at the top choose whether Monitor and Master get the sound after the
    plugins (lit) or before them (dark).
  - The square next to each plugin turns it on (filled) or off. A plugin that is off has a
    faded name.
  - Hover over a plugin to show its **gear** (open its window) and **bin** (remove it).
  - **+ Add plugin** opens the plugin browser. A long chain scrolls.
- **Faders.** The left fader is the channel's level in Monitor, the right one its level in
  Master. The scale between them is in decibels, with +6 at the top. The meters behind the
  faders hold their peaks for a moment. The level is shown under each fader, struck through
  when muted.
- **Buttons.** The headphones button mutes the channel in Monitor, the bars button mutes it in
  Master, and the chain link between them links the two faders. When linked, moving one fader
  moves the other by the same amount.

## Monitor and Master

The two strips on the right. Each has its own plugin chain, which processes the whole mix,
then a fader and a mute button.

Click a mix's name to pick its output device:

- **Monitor**: your headphones.
- **Master**: a device, or **No device**. Either way, other apps can record Master as the
  microphone **Vix Mix Master**.

The **ear** button on Master plays the Master mix through Monitor, so you hear exactly what
other apps record. Monitor's header shows an **MST** tag while it is on.

## Adding and editing channels

Click **ADD CHANNEL**, the narrow column after the last channel, and choose **App channel** or
**Hardware input**. You can have up to eight channels. If they do not all fit, scroll sideways
with the mouse wheel over them. Monitor and Master stay in place.

Click a channel's name to open its settings:

- **Name.** Saved when you close the panel.
- **Apps**, for an app channel. A search field and the list of apps: **Playing now** first,
  then **Seen before**. Tick an app to put it in this channel. An app that is already in
  another channel says so ("in Music"), and ticking it here moves it.

  An app is listed while it plays. After it stops, it stays listed if a channel has it, or if
  it played since Vix Mix started.

  Each game is its own app, including games that run through Proton or Wine. Some games only
  report the name of their sound library, such as "FMOD Ex App". Those are listed by the name
  of the game's program instead, for example "STRAFTAT".
- **Input**, for a hardware channel. The inputs on your machine. If the one in use is
  unplugged, it is marked **not connected**.
- **Remove channel.** You can undo this for five seconds.

## Plugins

### The plugin browser

Click **+ Add plugin** to open it. The search field is ready to type in.

- Type part of a plugin's name, its maker or its type.
- Pick one with the arrow keys, and press **Enter** to add it to the bottom of the chain.
- With the search empty, the list on the left filters by **Favorites** (star a plugin to add
  it), **Recent**, all plugins, a type or a maker.
- **Failed** lists the plugin files the last scan could not load, and why. Fix or remove them,
  then choose **Rescan plugins**.

### Plugin windows

Double-click a plugin, click its gear, or press **Enter** to open its window. The plugin draws
its own window, so it looks the same as in any other host.

Plugin windows need X11. On a Wayland desktop, Vix Mix runs through XWayland.

### Moving and copying plugins

Drag a plugin to move it within its chain, or onto any other strip, Monitor and Master
included. Hold **Ctrl** (or **Alt**) as you drop it to make a copy instead, with its settings.
Press **Escape** to cancel a drag.

### Red plugins

A plugin with an outlined square and a red name is not running. Either the plugin is no longer
on your machine, or it failed to start. Sound passes through it unchanged. Hover over it to see
why.

## Mouse and keyboard

| Action | How |
|---|---|
| Set a fader | Drag it, or click anywhere on it to jump there. Hold **Shift** for fine moves. |
| Reset a fader to 0 dB | Double-click it |
| Nudge a fader | Click it or Tab to it, then use the arrow keys (**Shift** for smaller steps). **Home** is the bottom, **End** the top. |
| Turn a plugin on or off | Click its square, or press **Space** when it has keyboard focus |
| Open a plugin's window | Double-click it, click its gear, or press **Enter** |
| Remove a plugin | Click its bin, or press **Delete** or **Backspace** |
| Move a plugin up or down | Drag it, or press **Alt+Up** or **Alt+Down** |
| Copy a plugin | Hold **Ctrl** (or **Alt**) while you drop it |
| Move between controls | **Tab** and **Shift+Tab**. **Enter** or **Space** presses a button. |
| Close a panel | **Escape**, **Done**, or click outside it |

## Preferences

Open the menu at the left of the header and choose **Preferences**.

- **Quantum**: the buffer size, 128, 256 or 512 samples. The default is 256. Smaller means
  less latency. Larger gives plugins more time per cycle, so fewer clicks. Vix Mix asks
  PipeWire for this size, but PipeWire also takes into account what other apps ask for.
- **Plugin folders**: up to 16 extra folders to scan for plugins. The standard places are
  always scanned: `~/.vst3` (including yabridge's `~/.vst3/yabridge`), `/usr/lib/vst3`,
  `/usr/lib64/vst3` and `/usr/local/lib/vst3`. Choose **Rescan plugins** after adding a
  folder.
- **Start at login**: starts Vix Mix when you log in. It uses your desktop's standard
  autostart, so it also shows up in your desktop's Autostart settings.

## Undo

When you remove a plugin or a channel, a message at the bottom of the window offers **Undo**
for five seconds. Undo puts it back where it was, with its settings. A restored plugin carries
on where it left off, so even a reverb's tail is kept.

Anything else you change, you can just change back.

## Where your settings are stored

- **Your setup**: `~/.config/vix-mix/setup.ron`, saved half a second after each change. It holds
  the channels, which apps go where, the devices, every fader and switch, and each plugin's
  settings.
- **Plugin scan results**: `~/.config/vix-mix/plugins.ron`. Later starts only rescan plugins
  that changed.
- **PipeWire nodes**, while Vix Mix runs: one per channel (like `vix-mix.ch1.mic`), Monitor's
  output (`vix-mix.monitor-out`) and Master's microphone (`vix-mix.master`, shown as
  "Vix Mix Master"). `pw-link -l` and `pw-top` list them.

Only one Vix Mix runs at a time. Starting it again brings the open window to the front.
Closing the window quits Vix Mix, and every app it routed goes back to your default output.
