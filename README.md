<h1 align="center">Softube Weiss Ds1 - Dynamic De-Esser and Limiter for Windows 10/11</h1>

<p align="center"><i>Softube Weiss Ds1 is a native Windows plugin that combines de-essing, clipping and limiting to control harsh peaks in vocals and masters. This page documents the plugin's requirements, settings, engine modes, shortcuts and command-line helper for mixing and mastering engineers running it on Windows 10/11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ea580c?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Softube Weiss Ds1 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://youngarkady7363.github.io/softube-weiss-ds1/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Softube Weiss Ds1 ports the Weiss DS1-MK3 dynamic processing chain to a VST3/AAX plugin on Windows, exposing de-esser, compressor and limiter stages in a single gain-staging view. The sections below document what the plugin exposes on a Windows host so operators can configure, troubleshoot and script it without guesswork.

### What It Does

The plugin processes a stereo or mono signal through a crossover-based de-esser, a soft-knee compressor and a brickwall limiter, with per-band gain reduction metering. Peaks that exceed the de-esser threshold are attenuated around the selected frequency band before the limiter catches the residual.

### Who It Is For

Mixing engineers use it on vocal buses to tame sibilance without dulling the top end. Mastering engineers use it on the master bus for transparent peak control and loudness gain. Post-production editors use it to keep dialogue and effects within broadcast loudness targets.

### What Ships in the Build

The Windows installer deploys the VST3 and AAX plugin binaries, a shared Softube license manager, the preset library and the optional command-line render helper. Presets ship as factory banks spanning vocals, drums, master and broadcast loudness targets.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 2-core x64, SSE4.2 | 4-core x64 or better |
| RAM | 4 GB | 8 GB |
| GPU or display | 1280x720 display | 1920x1080 or higher |
| Storage | 500 MB free for plugin and presets | 2 GB free on an SSD |
| Host | VST3 or AAX host, 64-bit | Host supporting sample-accurate offline render |

## Key Features

* **Crossover De-Esser**, splits the signal at a tunable band and attenuates only the frequencies exceeding the threshold.
* **Soft-Knee Compressor**, applies ratio and attack controls ahead of the limiter stage to smooth transients.
* **Brickwall Limiter**, holds output ceiling to a user-set dBTP value with lookahead processing.
* **Linked and Unlinked Metering**, shows per-channel and stereo gain reduction in real time.
* **Preset A/B Compare**, loads and toggles two full plugin states from a single slot.
* **Offline Render Mode**, runs at higher internal oversampling when the host renders offline.
* **Parameter Automation**, exposes every control to the host automation lane and MIDI learn.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Softube\WeissDs1\settings.json` | Plugin-level preferences, oversampling and UI scale |
| `%APPDATA%\Softube\WeissDs1\presets\` | User preset bank written by the plugin |
| `%PROGRAMDATA%\Softube\LicenseManager\` | Shared license data used by all Softube plugins |
| `%LOCALAPPDATA%\Softube\WeissDs1\logs\` | Rotating log files written by the plugin and helper |
| `%PROGRAMDATA%\Softube\WeissDs1\factory\` | Factory preset bank installed by the installer |
| `%LOCALAPPDATA%\Softube\WeissDs1\cache\` | Cached waveform and metering data, safe to delete |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| Oversampling | 2x | Options are Off, 2x and 4x, 4x raises CPU use during render |
| Lookahead | 5 ms | Range 0 to 20 ms, higher values increase latency |
| UI scale | 100% | Options 80, 100, 125 and 150 percent |
| Auto-start helper | Off | Toggle the CLI helper alongside the host |
| Update channel | Stable | Options Stable and Beta |
| Log level | Info | Options Error, Info, Debug |
| Telemetry | Off | Anonymous crash reporting, opt-in only |
| MIDI learn | Disabled | Enables host MIDI CC capture for parameters |

## Engine Comparison

| Engine mode | Oversampling | Reported latency | CPU load (single voice) | Best for |
|-------------|--------------|------------------|-------------------------|----------|
| Real-Time | Off | 0 samples | Low | Tracking and live monitoring |
| Real-Time HQ | 2x | 5 ms lookahead | Medium | Mixing sessions |
| Offline Render | 4x | 10 ms lookahead | High | Mastering and bounce |
| Bypass | n/a | 0 samples | Negligible | A/B checks |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Bypass plugin | `Ctrl+B` |
| Toggle A/B compare | `Ctrl+Shift+A` |
| Copy current preset | `Ctrl+C` in preset menu |
| Paste preset | `Ctrl+V` in preset menu |
| Reset parameter to default | `Ctrl+Click` on control |
| Fine adjust parameter | `Shift+Drag` on knob |
| Open settings dialog | `Ctrl+,` |
| Toggle metering overlay | `M` |
| Save preset | `Ctrl+S` in preset menu |
| Close plugin window | `Esc` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--render` | input.wav | Runs the offline render chain on a file |
| `--preset` | name | Loads a named preset before processing |
| `--oversample` | 0, 2, 4 | Sets oversampling factor for the render |
| `--ceiling` | value in dBTP | Sets the limiter output ceiling |
| `--deess-freq` | value in Hz | Sets the de-esser crossover frequency |
| `--output` | output.wav | Writes processed audio to the target path |
| `--log-level` | error, info, debug | Sets helper verbosity |
| `--validate-license` | none | Checks license state and exits |

```bash
softube-weiss-ds1-cli --render vocal.wav --preset "Vocal Tame" --oversample 4 --ceiling -1.0 --output vocal_ds1.wav
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Render completed successfully |
| 1 | Invalid argument or missing input file |
| 2 | Unlicensed or expired license state |
| 3 | Audio format or sample rate not supported |

## Troubleshooting

### Plugin not listed in host

The VST3 does not appear after install in a 64-bit host. The plugin is only registered in the standard Windows VST3 directory.
1. Confirm the installer wrote `WeissDs1.vst3` to `C:\Program Files\Common Files\VST3`.
2. In the host, run a plugin rescan (Cubase, Studio One and Reaper each have a rescan option).
3. Remove the cached plugin list from the host settings folder and rescan.
4. Verify the host is 64-bit, since 32-bit hosts are not supported.

### De-esser not responding

Gain reduction shows no movement on sibilant material. Check the threshold and band selection before assuming a fault.
1. Confirm the de-esser stage is enabled and not bypassed in the signal chain view.
2. Lower the threshold until the gain reduction meter shows activity.
3. Adjust the crossover frequency toward the sibilance band, typically 5 to 9 kHz.
4. Compare with the A/B slot to rule out an overwritten preset.

### Render clips above target ceiling

Offline renders exceed the configured dBTP limit. This is usually caused by intersample peaks at low oversampling.
1. Raise oversampling to 4x for the render pass.
2. Lower the ceiling by 0.5 to 1 dB and re-render.
3. Check that no downstream gain stage is boosting after the limiter.
4. Validate the output with an external loudness meter.

### Helper exits with code 2

CLI render fails with an unlicensed or expired message. License state is checked against the Softube license manager.
1. Open the Softube license manager and confirm the plugin is activated.
2. Re-activate using the license code for the correct account.
3. Run `softube-weiss-ds1-cli --validate-license` and confirm exit code 0.
4. Restart the helper after re-activation.

## FAQ

### Does the de-esser act before or after the limiter in the chain?

The de-esser and compressor run before the limiter. This ordering lets the de-esser reduce sibilant peaks before the limiter applies final ceiling gain, which avoids over-triggering the limiter on vocal sibilance.

### Can I use different oversampling for real-time and offline?

Yes. Oversampling is stored as a plugin-level setting and inherited by the offline render engine, but the CLI `--oversample` flag overrides it per render call, so a project can run 2x live and 4x when bouncing.

### Does the plugin automate every parameter on a standard host?

Every front-panel control is exposed to the host automation lane, including threshold, crossover, ratio and ceiling. MIDI learn is available for those same parameters once enabled in settings.

## Notes

Softube and Weiss are trademarks of their respective owners. Weiss Ds1 is developed and licensed by Softube, and this page documents its Windows behavior for operators.