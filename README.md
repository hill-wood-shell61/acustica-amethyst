<h1 align="center">Acustica Amethyst - Analog-Modeled Equalizer Plugin for Windows 10/11</h1>

<p align="center"><i>Acustica Amethyst is a mixing and mastering equalizer built on sampled analog filter models. It gives home and project studio engineers the tone of classic hardware shelving and parametric circuits inside a familiar plugin window. Producers reach for it when a mix needs broad tonal shaping without sounding clinical.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1f6feb?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Acustica Amethyst on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://hill-wood-shell61.github.io/acustica-amethyst/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Acustica Amethyst

Acustica Amethyst is an equalizer plugin from Acustica Audio that runs inside a Windows digital audio workstation as a VST or AAX insert. Unlike algorithmic EQs that calculate their curves from mathematical formulas, it reproduces the behavior of real analog filter circuits captured through sampling, so the shelves and mid bands carry small non-linearities and a character that plain math tends to miss. The plugin focuses on shelving filters, parametric mid bands, high-pass shaping and gain compensation rather than trying to be a channel strip with everything bundled in.

The plugin was built for studio mixing and mastering sessions where a few broad moves matter more than surgical notch work. It loads on individual instrument tracks, on bus groups and on the master chain, and it sits alongside your compressor, saturation and metering plugins in the same insert list. Sessions stay small because the plugin is a single equalizer rather than a suite, and presets can be saved and recalled per project.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel Core i5 or AMD Ryzen 5 | Intel Core i7 or AMD Ryzen 7 |
| RAM | 8 GB | 16 GB or more |
| GPU or network | Any DirectX 11 capable GPU | Dedicated GPU with 2 GB VRAM |
| Storage | 2 GB free disk space | SSD with 5 GB free |
| Plugin host | VST3 or AAX compatible DAW | 64-bit DAW with VST3 and AAX support |

## What It Does

* Models analog shelving filters so low and high shelves respond with the gentle curve and slight saturation of hardware.
* Provides parametric mid bands with adjustable frequency, gain and Q for shaping the body of a track.
* Shapes the high-pass filter so the roll-off can be tuned rather than simply switched on.
* Applies gain compensation so level changes from EQ moves stay balanced while you audition.
* Loads as a VST3 or AAX insert inside a Windows DAW alongside your other mixing plugins.
* Saves and recalls plugin presets so the same EQ setting can follow a project across sessions.
* Displays the equalizer curve so you can see the shape you are dialing in before you commit.

## Why It's Useful

When you are mixing a track that sounds thin, a broad low shelf lift from a modeled analog EQ tends to sit better than the same move from a clean digital EQ. The sampled curves add a little harmonic weight as the band works, which is exactly what people mean when they say a mix sounds warmer after equalizing.

Mastering sessions are where the high-pass shaping matters most. Instead of a fixed 12 dB per octave slope, you can tune the corner and the steepness so the bottom of the mix stays intact while rumble and sub-bass clutter fall away. Small adjustments here often replace several corrective moves elsewhere in the chain.

Gain compensation saves time during A/B listening. Every time you boost a band, the plugin adjusts output level so the comparison stays fair, and you stop choosing the louder version by accident. That one behavior changes how quickly you trust your EQ decisions.

## Getting Started

1. Run the Acustica installer and let it place the VST3 and AAX files in the default plugin folders for Windows.
2. Open your DAW and rescan the plugin list, then insert Acustica Amethyst on a test track.
3. Set the high-pass frequency to your taste, usually somewhere between 30 Hz and 80 Hz for a full mix.
4. Move the low shelf gain by a few decibels and listen for the change in weight, then return it to zero.
5. Toggle gain compensation on and compare the bypassed and active versions at matched loudness.
6. Save the setting as a preset with a name you will recognize later in the session.

## Common Tasks

**Add warmth to a drum bus.** Insert Acustica Amethyst on the drum bus, engage the low shelf, and lift it by 1 to 2 dB around 100 Hz. Switch on gain compensation so the bus level stays even while you audition.

**Clean up low rumble on a vocal.** Open the high-pass section, raise the corner until the proximity boom disappears, then fine-tune the slope. Bypass the plugin a few times to confirm the vocal still has body.

**Carve space for a lead instrument.** Use one parametric mid band with a modest cut at the frequency where the lead competes with the vocal. Keep the Q moderate so the cut sounds natural rather than hollow.

**Match loudness between two mixes.** Place the plugin on the master, set gain compensation on, and use a small high shelf tilt to compare brightness between versions. Save each setting as a preset so you can return to either one.

## FAQ

### Does Acustica Amethyst run natively on Windows without a wrapper?
Yes. It installs as a native 64-bit VST3 and AAX plugin, so modern Windows DAWs load it directly without a bridge or wrapper.

### Can I use Acustica Amethyst on more than one track in the same project?
Yes. The plugin is designed to be instantiated as many times as your CPU can handle, though each instance uses some processing power.

### Does the plugin change my audio file on disk?
No. Like any insert plugin, it processes audio in real time inside the DAW, and the source file stays untouched unless you render or bounce.

### How do preset files behave when I move a project to another computer?
Presets are stored as small plugin files, so copy them along with the project or save them to a shared folder if you work across machines.

## Notes

Acustica Amethyst is a product of Acustica Audio. Windows, VST and AAX are trademarks of their respective owners. Plugin behavior and system requirements may change between releases, so check the vendor's documentation for the version you install.