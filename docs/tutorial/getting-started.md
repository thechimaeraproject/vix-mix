# Getting started

This guide takes you from a fresh install to a working mix: your mic and your music in your
headphones, and the same mix available as a microphone in Discord or OBS. It takes about ten
minutes.

You need:

- Vix Mix installed (see [Install Vix Mix](../cookbook/install-on-fedora.md))
- Headphones
- A microphone
- An app that plays sound, like Spotify or a browser

## How Vix Mix works

- A **channel** is one sound source. It is either a hardware input, like a microphone, or a
  group of apps, like Spotify and a browser grouped as "Music". You can have up to eight.
- There are two **mixes**. **Monitor** is what you hear. **Master** is what everyone else
  hears. Other apps can record Master as a microphone called **Vix Mix Master**, and it can
  also play to an output device of its own.
- Every channel has two faders, one per mix. The left fader sets how loud the channel is in
  your headphones (Monitor). The right fader sets how loud it is for everyone else (Master).

![The console: six channels on the left, Monitor and Master on the right](../design/prototype/egui-look-gate.png)

## 1. Choose your headphones

1. Start Vix Mix from the app launcher.

   On the first start there is one channel, **Mic**, and a banner at the top asks you to pick
   an output for Monitor. Vix Mix does not guess which device is your headphones.

2. Click **Monitor** at the top of its strip.
3. Pick your headphones and click **Done**.

The banner goes away, and the header shows the audio running: the sample rate, the buffer
size, the latency, and the DSP load.

## 2. Set up your microphone

1. Click **Mic** at the top of the first strip.
2. Pick your microphone from the list of inputs and click **Done**.

Talk into it. The meters behind both of Mic's faders should move. The left one is your voice
in your headphones, the right one is your voice in Master.

## 3. Add a channel for music

1. Start playing something in Spotify or a browser.
2. Click **ADD CHANNEL**, the narrow column after the last channel, and choose **App channel**.
3. Type `Music` as the channel's name.
4. Below the name, tick Spotify (or your browser) in the list of apps playing now.
5. Click **Done**.

The music now plays through the Music channel. Its meters move, and you hear it in your
headphones.

Good to know:

- Vix Mix remembers which channel an app belongs to. Spotify goes to Music every time it
  starts, even if it started before Vix Mix.
- An app can only be in one channel. Ticking it in another channel moves it there.
- Apps that are not in any channel play to your desktop's default output as usual.

## 4. Add a plugin to your microphone

Vix Mix finds the VST3 plugins installed on your machine, including Windows plugins bridged
with yabridge.

1. On the Mic strip, click **+ Add plugin**.
2. Type part of the plugin's name, its maker or its type, like `comp` or `eq`.
3. Pick it with the arrow keys and press **Enter**.

The plugin is now in Mic's chain.

- **Double-click** the plugin to open its window and set it up.
- Click the **small square** on its left to turn it off and on, so you can compare.
- Add more plugins and they run top to bottom. Drag a plugin to reorder the chain.

Plugin not listed? It is in a folder Vix Mix does not scan. Open the menu at the left of the
header, add the folder in **Preferences**, then choose **Rescan plugins** from the same menu.

## 5. Set the levels for each mix

Each channel has these controls:

| Control | What it does |
|---|---|
| Left fader | The channel's level in Monitor (your headphones) |
| Right fader | The channel's level in Master (everyone else) |
| Headphones button | Mutes the channel in Monitor |
| Bars button | Mutes the channel in Master |
| Chain-link button | Links the two faders, so moving one moves the other by the same amount |
| **MON** and **MST**, at the top of the chain | Lit: that mix gets the sound after the plugins. Dark: it gets the sound before the plugins. |

New channels start with the faders linked and MON and MST lit. To set the two faders
separately, turn the link off first. For example, you might want your mic quieter in your
headphones than in Master.

Drag a fader to move it. Hold **Shift** for fine moves, and double-click to reset it to 0 dB.

## 6. Use Master as your microphone

In Discord, OBS or any other app that records, choose **Vix Mix Master** as the input device.
It carries everything you sent to Master, like your processed voice and your music.

If you add a channel for your voice chat app, mute that channel in Master. Otherwise the
people in the call hear themselves.

Master does not need an output device to work as a microphone. If you also want to hear it
somewhere, like on speakers or a second interface, click **Master** and pick a device. It
starts with **No device**.

## 7. Hear what everyone else hears

Click the **ear** button under Master's fader. Your headphones now play the Master mix, so you
hear exactly what Discord and OBS get. Monitor's strip shows an **MST** tag as a reminder.

Click the ear again to go back to your own mix.

## 8. There is nothing to save

Vix Mix saves every change automatically, including plugin settings. If you remove a plugin or
a channel by mistake, click **Undo** in the message at the bottom of the window. It stays for
five seconds.

When you close Vix Mix, your apps go back to your default output. When you start it again,
everything comes back as it was, and each app returns to its channel when it plays.

## What next

- [The console](the-console.md): every control, keyboard shortcut and setting.
- [Start Vix Mix at login](../cookbook/install-on-fedora.md): step 5 of the install guide.
- [Control Vix Mix from outside](../cookbook/control-from-outside.md): hotkeys, scripts and
  Stream Deck buttons.
- [Troubleshooting](troubleshooting.md): banner messages, missing plugins, and apps that do not
  show up.
