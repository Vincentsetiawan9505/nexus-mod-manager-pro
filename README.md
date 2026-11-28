<h1 align="center">Nexus Mod Manager Pro - Mod Library and Load Order Manager on Windows 10/11</h1>

<p align="center"><i>Nexus Mod Manager Pro installs, organizes, and updates mods for Skyrim, Fallout, and other supported titles, resolving plugin and asset conflicts so a modded playthrough launches cleanly from one library. This page documents requirements, configuration paths, settings, CLI flags, shortcuts, and fixes for modders and administrators running the Windows 10/11 build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-1f6feb?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Nexus Mod Manager Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://vincentsetiawan9505.github.io/nexus-mod-manager-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Nexus Mod Manager Pro is a Windows mod deployment client for Bethesda-style game directories. It maintains a single content library, deploys mods through hardlinks or virtual file system (VFS) mapping, and writes plugin order to the game's load order files.

### What It Does

The client downloads archives from configured sources, verifies hashes, extracts to a per-profile staging directory, and deploys into the game folder by link or VFS. Conflict detection runs per-file and per-plugin so overlapping assets and ESP/ESM/ESL records surface before launch.

### Who It Is For

Modders maintaining multiple concurrent load orders (vanilla-plus, survival, heavy ENB builds) and administrators provisioning shared mod stations. Profiles keep save-critical plugin order isolated, so switching builds does not require reinstall passes.

### What Ships in the Build

The installer deploys the main GUI executable, a headless CLI helper, a VFS driver component for Win10/11, the archive extraction backend, and the profile database service. A portable ZIP build is also published for machines without install rights.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or better |
| RAM | 4 GB | 16 GB for 500+ plugin load orders |
| GPU or display | 1280x720, DX11 class | 1920x1080, DX12 class |
| Storage | 8 GB free for app and staging | 80 GB SSD for full mod libraries and archives |
| Game support | One supported title installed on NTFS | Multiple titles on NTFS, archives on a second SSD |

## Key Features

* **Profile Isolation** , stores plugin order, deployment map, and INI overrides per profile and switches them atomically.
* **Conflict Resolution** , computes per-file winners across loaded mods and writes the winning asset into the deployed tree.
* **Plugin Order Solver** , sorts ESP/ESM/ESL masters before dependents and flags missing or cyclic master references.
* **Hash-Verified Downloads** , compares archive checksums against source metadata before extraction.
* **VFS Deployment** , maps mod files into the game directory without copying, preserving the vanilla install.
* **Bulk Update Pass** , scans tracked mods for newer file versions and stages updates without redeploying untouched mods.
* **Save-Game Guard** , blocks profile switches when the active save references plugins absent from the target profile.
* **Headless CLI** , exposes deploy, sort, verify, and update operations for scripting and scheduled tasks.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\NexusModManagerPro\` | Per-user cache, log files, and extracted archive temp |
| `%APPDATA%\NexusModManagerPro\profiles\` | Profile definitions, plugin order lists, and deployment manifests |
| `%APPDATA%\NexusModManagerPro\settings.json` | User-level settings, paths, and update channel |
| `%PROGRAMDATA%\NexusModManagerPro\vfs\` | Machine-wide VFS driver configuration and mapping state |
| `%PROGRAMDATA%\NexusModManagerPro\logs\` | Service and driver logs for deployment diagnostics |
| `%USERPROFILE%\Documents\NexusModManagerPro\exports\` | Exported mod lists, load order snapshots, and diagnostics bundles |

| Setting | Default | Notes |
|---|---|---|
| Deployment method | VFS | Switch to Hardlink on drives without VFS support |
| Auto-sort plugins on deploy | On | Disable for hand-maintained order lists |
| Update channel | Stable | Beta exposes pre-release client builds |
| Log level | Info | Set to Debug when filing deployment diagnostics |
| Telemetry | Off | Opt-in usage statistics only, no mod content sent |
| Archive cache retention | 30 days | Purged archives require re-download on reinstall |
| Launch game after deploy | Off | Enable to hand off to the game executable automatically |

## Mode Comparison

| Mode | Deployment cost per mod | Disk overhead | Vanilla files touched | Best for |
|---|---|---|---|---|
| VFS | Low, mapping only | Near zero | No | Large libraries, quick profile switches |
| Hardlink | Medium, link creation | Near zero | No | Drives without VFS driver support |
| Copy | High, full file copy | Full mod size | No | Portable drives, backup validation |
| Direct install | High | Full mod size | Yes | Legacy single-profile setups, last resort |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open profile switcher | `Ctrl+Shift+P` |
| Deploy current profile | `Ctrl+D` |
| Run plugin sort | `Ctrl+Shift+S` |
| Open conflict view | `Ctrl+Shift+C` |
| Refresh tracked mods | `F5` |
| Open settings | `Ctrl+,` |
| Copy selected mod file path | `Ctrl+Shift+C` in file list |
| Toggle deployment method | `Ctrl+Shift+M` |
| Export load order snapshot | `Ctrl+E` |
| Open log folder | `Ctrl+Shift+L` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--profile` | `<name>` | Selects the profile to operate on |
| `--deploy` | none | Deploys the selected profile into the game directory |
| `--sort` | none | Sorts plugins and writes the load order file |
| `--verify` | none | Checks deployed files against the profile manifest |
| `--update` | none | Scans tracked mods for newer versions and stages them |
| `--export` | `<path>` | Writes a mod list or load order snapshot to the given path |
| `--game` | `skyrimse\|fo4\|fo76\|starfield` | Targets a specific supported game |
| `--headless` | none | Suppresses GUI dialogs for scheduled runs |

```bash
NexusModManagerPro.CLI.exe --game skyrimse --profile "Survival" --sort --deploy --headless
```

| Exit Code | Meaning |
|---|---|
| 0 | Operation completed successfully |
| 1 | Invalid arguments or unknown profile |
| 2 | Deployment conflict blocked the operation |
| 3 | Missing master or cyclic plugin reference |
| 4 | Game directory not writable or VFS driver unavailable |

## Troubleshooting

### Plugin order resets after every deploy

The auto-sort setting is overriding a hand-maintained order list.

1. Open Settings and disable "Auto-sort plugins on deploy".
2. Export the current load order with `Ctrl+E` to keep a snapshot.
3. Re-run the sort manually with `Ctrl+Shift+S` and confirm the written order.
4. Verify the game's `plugins.txt` timestamp updates after deploy.

### VFS driver reports unavailable at launch

The machine-wide VFS component is not registered or was blocked by policy.

1. Check `%PROGRAMDATA%\NexusModManagerPro\vfs\` for a mapping state file.
2. Re-run the installer as administrator and select the VFS component.
3. Switch the profile deployment method to Hardlink as a fallback.
4. Re-deploy the profile and confirm files appear in the game directory.

### Downloads fail hash verification

Archive checksum does not match the source metadata, usually a partial download.

1. Purge the archive from the local cache for that mod.
2. Re-download the file from the source and let the client re-verify.
3. Confirm disk space on the cache drive exceeds the archive size.
4. If the mismatch persists, report the file and mod ID with the debug log.

### Deploy blocks with a missing master warning

A loaded plugin references a master that is not present in the profile.

1. Open the conflict view with `Ctrl+Shift+C` and read the master warning.
2. Add the missing master mod to the profile and re-deploy.
3. If the master is intentionally absent, remove the dependent plugin.
4. Run `--verify` from the CLI to confirm the profile is clean.

## FAQ

### Can two profiles share the same archive cache?

Yes. The archive cache under `%LOCALAPPDATA%\NexusModManagerPro\` is shared across profiles, and each profile holds only its own deployment manifest and plugin order. Purging the cache affects every profile that relies on those archives.

### Does switching profiles modify my save games?

No. Profile switches rewrite plugin order and deployment maps only. The Save-Game Guard blocks a switch when the active save references plugins absent from the target profile, preventing accidental corruption.

### How do I keep a modded build reproducible across machines?

Export a load order snapshot with `Ctrl+E`, then apply it on the second machine after installing the same mods. The CLI `--export` flag produces the same snapshot format for scripted provisioning.

## Notes

Nexus Mod Manager Pro is an independent mod management client. Nexus Mods, Bethesda, Skyrim, Fallout, and Starfield are trademarks of their respective owners. Game support and supported titles may change between client releases.