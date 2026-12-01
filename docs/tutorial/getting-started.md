# Getting started

Your first mix, from a fresh install to your voice and your music in your headphones, with the
same mix as a microphone in Discord or OBS. It takes about ten minutes. You need Vix Mix
installed ([Install Vix Mix](../cookbook/install-on-fedora.md)), headphones, a microphone, and
an app that plays sound (Spotify, a browser).

Two ideas carry the whole console:

- A **channel** is one source of sound: a hardware input (a microphone, an interface's input)
  or a group of apps (Spotify and a browser together as "Music"). There are up to eight.
- Every channel has two **sends**, one to each **mix**. **Monitor** is what you hear.
  **Master** is what everyone else hears: other apps record it as a microphone called
  "Vix Mix Master", and it can also play to a device of its own.

So each channel has two faders: the left one sets how loud it is in your headphones, the right
one how loud it is for the people listening.

![The console: six channels on the left, Monitor and Master on the right](../design/prototype/egui-look-gate.png)

## 1. Pick where you listen

Start Vix Mix from the launcher. On a first start there is one channel, Mic, and a banner
across the top asks for an output for Monitor: Vix Mix does not guess which device is your
headphones.

Click **Monitor**'s name at the top of its strip, pick your headphones in the list, and press
Done. The banner goes, and the header shows the audio running: `48 kHz`, `256 samples`,
`5.3 ms` and the DSP load, how much of each audio cycle the mixer uses.

## 2. Bring in your microphone

Click **Mic** at the top of the first strip. Its panel has the channel's name, then the
inputs the machine has: pick your microphone and press Done. When you talk, the meters under
both of Mic's faders move: the left one is your voice in your headphones, the right one your
voice in Master. Step 5 sets them apart.

## 3. Add a channel for music

Start playing a song in Spotify (or a video in a browser), then press **ADD CHANNEL**, the
narrow column after the last channel, and choose **App channel**. The new channel's panel opens
with its name ready to type over: call it Music. Below the name, the apps playing now are
listed: tick Spotify, and press Done.

The song now plays through the Music channel: its meters move, and the music is in your
headphones through Monitor. An app is in one channel at a time, so ticking it in another
takes it out of this one. Vix Mix remembers the app: it goes to Music every time it starts,
whether or not Vix Mix was running first. An app no channel names plays to the desktop's
default output as it always did.

## 4. Put a plugin on your microphone

Vix Mix finds the VST3 plugins installed on the machine, Windows plugins bridged by yabridge
included. On the Mic strip, press **+ Add plugin**. Type a few letters of a plugin's name, a
maker or a type ("comp", "eq"), pick it with the arrow keys, and press Enter.

The plugin is now in Mic's chain. Double-click it to open its own window and set it up. The
small square at its left turns it off and on, so you can compare. Add more and they run top to
bottom; drag one to reorder the chain.

If a plugin you have is not listed, it is in a folder Vix Mix does not look in: add the folder
in Preferences (the menu at the header's left) and choose Rescan plugins from the same menu.

## 5. Choose what each mix gets

At the top of each channel's chain, **MON** and **MST** say whether the chain's processed sound
goes to Monitor and to Master. Lit, that mix gets the sound through the plugins; dark, it gets
the input as it came in. Both are lit on a new channel.

The two faders set each send's level, and the buttons under them mute it: the headphones button
mutes the Monitor send, the bars button the Master send. The chain-link button between them
links the faders, so moving one moves the other by the same amount; it is on for every new
channel. Turn it off to set the two apart: Mic quieter in your headphones than in Master, say,
if hearing yourself is distracting. Drag a fader anywhere on it, hold Shift for fine moves, and
double-click it for 0 dB.

## 6. Use Master as your microphone

In Discord, OBS or any app that records, pick **Vix Mix Master** as the input device. It
carries everything you sent to Master: your processed voice, the music. If you add a channel
for the voice chat app itself, mute its Master send so the people in the call do not hear
themselves come back.

Master needs no output device to work as a microphone. To play it somewhere too, a speaker or a
second interface, pick a device in Master's panel; "No device" is the first choice.

## 7. Hear what everyone else hears

Press the **ear** button under Master's fader. Monitor now plays the Master mix, and Monitor's
strip shows an MST tag to remind you: your headphones hear exactly what Discord and OBS hear.
Press it again to go back to your own mix.

## 8. Nothing to save

Every change is saved half a second after you make it, plugin settings included, in
`~/.config/vix-mix/`. Removed a plugin or a channel by mistake? The message at the bottom of the
window has an **Undo** for five seconds, and it puts it back exactly as it was.

When you close Vix Mix, every app it routed goes back to the default output. When you start it
again, the channels, faders, devices and plugins come back as they were, and each app returns to
its channel when it plays.

## What next

- [The console](the-console.md): every control, the keys, the plugin browser and the
  preferences.
- [Start at login](../cookbook/install-on-fedora.md): step 5 of the install.
- [Control it from outside](../cookbook/control-from-outside.md): a mute on a hotkey, a plugin
  switched from a script, a Stream Deck button.
- [When something is wrong](troubleshooting.md): the banner's messages, plugins that do not
  show, apps that do not arrive.
