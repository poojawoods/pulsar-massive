<h1 align="center">Pulsar Massive - Modular Effects Rack for Windows 10/11</h1>

<p align="center"><i>Pulsar Massive is a modular audio effects rack for Windows that stacks dynamics, EQ, saturation, and preset morphing in a single signal chain. It is built for electronic music producers and mix engineers who want to build custom processing chains without juggling several separate plugins. The interface keeps every module visible so you can hear and see how each stage shapes the sound.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-7e57c2?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Pulsar Massive on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://poojawoods.github.io/pulsar-massive/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Pulsar Massive

Pulsar Massive is a modular audio effects rack from Pulsar Audio that runs on Windows as a VST3 and standalone application. Unlike single-purpose plugins that do one job, it lets you arrange multiband dynamics, parametric EQ, and saturation modules in any order and save the whole chain as a preset. That flexibility is the main thing that separates it from the fixed-signal-path channel strips most mixing tools follow.

The rack was designed for electronic music production and mixing sessions where a track needs layered tone shaping rather than one clean processor. It handles live audio through an ASIO interface as well as offline rendering of exported stems, and it works alongside a DAW rather than replacing it. Presets can morph between two states, which makes it practical for building transitions and automating gradual changes during a session.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 16 GB |
| GPU or network | No dedicated GPU required | Any DirectX 11 capable GPU |
| Storage | 500 MB free | 2 GB free on an SSD |
| Host | VST3-compatible DAW | DAW with sidechain routing support |

## What It Does

* Loads multiband dynamics modules that split the signal into adjustable frequency bands before compressing or expanding each one.
* Draws parametric EQ curves with draggable nodes and per-band gain, frequency, and Q controls.
* Adds saturation stages that color the signal with harmonic distortion at adjustable drive levels.
* Reorders processing modules in the rack so dynamics can run before or after EQ and saturation.
* Morphs between two saved preset states over a set time, letting transitions evolve smoothly during playback.
* Routes sidechain input from another track so dynamics react to a kick or vocal instead of the main signal.
* Renders the full rack chain to an audio file for offline processing without a DAW.

## Why It's Useful

Mixing electronic music often means chaining several plugins to get a drum bus to sit right: a multiband compressor here, an EQ there, then a saturator to glue it together. Every extra plugin adds latency and another window to manage. Pulsar Massive puts those stages in one rack so the order is visible and the whole chain saves and recalls as a single preset.

Preset morphing solves a specific problem that comes up constantly in arrangement work. When a filter sweep or a build needs to happen over eight bars, automating several parameters across multiple plugins is tedious and easy to break. With morphing, you set the start state and the end state and let the rack interpolate, which keeps the transition consistent every time you play it back.

It also removes a common source of mistakes in collaborative sessions. If someone else opens your project and does not have the same third-party plugins installed, your chain falls apart. Keeping dynamics, EQ, and saturation inside one tool means fewer dependencies and a mix that still sounds the way you left it on another machine.

## Getting Started

1. Run the Pulsar Massive installer and complete the setup wizard, then restart your DAW so it rescans plugin folders.
2. Open your DAW and add Pulsar Massive to an audio track from the VST3 plugin list.
3. Click the Settings gear and set the audio device and buffer size, using your ASIO interface if you have one.
4. Drag a dynamics module into the first rack slot, then add an EQ module after it.
5. Play your track and adjust the EQ nodes while watching the gain reduction meter on the dynamics module.
6. Save the chain as a preset from the preset menu so you can recall it in another session.

## Common Tasks

**Tame a boomy kick drum.** Add a multiband dynamics module, set the low band crossover around 120 Hz, and lower the threshold until the boom compresses. Follow it with an EQ dip at the offending frequency.

**Build an eight-bar filter transition.** Set preset A with the EQ open and preset B with the high frequencies rolled off, then set the morph time to match the section length. Start the morph at the top of the build.

**Add harmonic warmth to a synth bus.** Insert a saturation module after the EQ stage and raise the drive until the second harmonic reading climbs. Keep the output trim matched to the input so the level does not jump.

**Sidechain the pad to the kick.** Enable the sidechain input on the dynamics module, route the kick track to it, and set a fast release so the pad ducks and recovers on each beat.

## FAQ

### Can Pulsar Massive run without a DAW?
Yes. The standalone application opens its own audio device and lets you process live input or load a file, which is useful for testing a chain before committing it to a project.

### How many modules can I stack in one rack?
The rack accepts multiple slots and you can fill them with any combination of dynamics, EQ, and saturation modules. There is a practical limit based on CPU, but the interface does not cap you at a fixed number.

### Does preset morphing work with third-party presets?
Morphing operates on the parameters inside Pulsar Massive's own modules, so it works with any preset saved in the rack format. Presets from other plugin formats cannot be loaded into the rack.

### What audio formats can I render offline?
The standalone renderer exports WAV files at sample rates up to 192 kHz. Bit depth options include 16, 24, and 32-bit float, depending on what your downstream workflow needs.

## Notes

Pulsar Massive is a product of Pulsar Audio. Windows, VST, and ASIO are trademarks of their respective owners. Feature availability and interface details may differ between releases, so check the version notes for your build.