<div align="center">

<img src="media/portwatch/icon.png" alt="VIper Mod Manager logo" width="96" />

# VIper Mod Manager: GTA VI (GTA 6) Mod Manager, In-Game Overlay & 216+ Mod Marketplace

[![Latest Release](https://img.shields.io/github/v/release/viper-community/viper-mod-manager?style=flat-square&label=Release&color=00a2ed)](https://github.com/viper-community/viper-mod-manager/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/viper-community/viper-mod-manager/total?style=flat-square&color=22c55e)](https://github.com/viper-community/viper-mod-manager/releases)
[![Mod Marketplace](https://img.shields.io/badge/viper--mods.com-216%2B%20Verified%20Mods-ff3e8a?style=flat-square)](https://viper-mods.com/mods)
[![Framework & SDK](https://img.shields.io/badge/VIper%20Framework-Loader%20%26%20Rust%20SDK-8a2be2?style=flat-square)](https://github.com/viper-community/viper)
[![Languages](https://img.shields.io/badge/Languages-29-6366f1?style=flat-square)](#features)
[![License](https://img.shields.io/badge/License-GPL--3.0%2B-10b981?style=flat-square)](LICENSE)
[![Discord](https://img.shields.io/badge/Discord-Join-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/4hbkVNgXy)
[![Fluxer](https://img.shields.io/badge/Fluxer-Join-00c2a8?style=flat-square)](https://fluxer.gg/UBSYJ8Tg)

<br/>

**English** | [中文](README.zh-CN.md) | [Русский](README.ru.md) | [Español](README.es.md) | [Português](README.pt-BR.md) | [Türkçe](README.tr.md)

<br/>

<p>
  <img src="media/trainer-menu.jpg" alt="VIper Trainer F4 mod menu running in GTA VI (GTA 6) on PC" width="100%" />
</p>

<p>
  <img src="media/portwatch/marketplace.jpg" alt="VIper Mod Marketplace — 216+ free signed GTA VI (GTA 6) PC mods" width="100%" />
</p>

<p>
  <img src="media/portwatch/launcher.jpg" alt="VIper Mod Manager — managed GTA VI runtimes, Performance Mode and unified saves" width="100%" />
</p>

**[Download (`viper-mod-manager.zip`)](https://github.com/viper-community/viper-mod-manager/releases/latest/download/viper-mod-manager.zip)** &nbsp;&middot;&nbsp;
**[Browse 216+ GTA VI Mods](https://viper-mods.com/mods)** &nbsp;&middot;&nbsp;
**[Install Guide](https://viper-mods.com/gta-6-mods-install-guide)** &nbsp;&middot;&nbsp;
**[Standalone Framework & SDK](https://github.com/viper-community/viper)** &nbsp;&middot;&nbsp;
**[Discord](https://discord.gg/4hbkVNgXy)**

</div>

---

**VIper Mod Manager** (`viper-mod-manager.exe`) is the free, open-source **GTA VI (GTA 6) PC mod manager, in-game overlay (`F10` / `Ctrl+R`), bundled `F4` trainer, and 216+ verified mod marketplace** built on top of **[VIper Framework](https://github.com/viper-community/viper)**. Install trainers, mod menus, VR (OpenXR), co-op & multiplayer, `.glb`/`.vrm` character & vehicle model replacements, outfits, police roleplay, and FPS boosters in **one click** across Darner, LARP, Clancy, ReVIctory, FoxHound, VIctory, VODKA, and Ocean Drive — with your original game `.exe` **100% untouched**.

---

# Is This The Project You Are Looking For?

| Who you are | Where to go |
|---|---|
| **I am a player who wants to install GTA VI (GTA 6) mods in 1 click** | **This is the repo for you!** |
| **I am a developer who wants to make VIper mods (or want a minimal zero-UI loader)** | Visit the **[VIper Framework repo](https://github.com/viper-community/viper)** |

---

## Features

- **216+ Verified Mod Marketplace ([viper-mods.com/mods](https://viper-mods.com/mods)):** One-click install, Ed25519-signed catalog & SHA-256 verification, automatic updates, favorites, tags, and instant rollback (`mods/.backups/`).
- **In-Game Overlay (`F10` / `Ctrl+R`):** Install, toggle, configure, and live hot-reload GTA VI mods without leaving the game (via `\\.\pipe\VIperCore-<pid>` IPC).
- **Bundled VIper `F4` Trainer:** Spawn all 327+ vehicles, weapons, companions & props, god mode, wanted level, cash/wallet, persistent 8-slot garage, teleports, time & weather, plus per-row hotkey binding.
- **Custom `.ui.html` Mod Settings & Key Bindings:** Visual HTML settings pages per mod, toggleable Reserved Keys, automatic non-clashing `F5`–`F12` bindings, and profiles.
- **Unified Saves & Managed Runtimes:** Keeps saves synced across every runtime, automatic `version.dll` proxy fallback when `xinput1_4.dll` is in use, Performance Mode presets, **VISE coexistence**, and 3D Web Phone surface supervision.
- **Creator Tools & 29 Languages:** Built-in Mod Upload, My Mods tracking, and full interface localization across **29 languages**.

> **Prefer a minimal, zero-UI install with no desktop app?**
> Use the standalone **[VIper Framework](https://github.com/viper-community/viper)** (`viper-framework.zip`) instead.

---

## How To Install (30 Seconds)

Only download official releases from **[viper-mods.com/download](https://viper-mods.com/download)** or **[GitHub Releases](https://github.com/viper-community/viper-mod-manager/releases)**.

1. Download **`viper-mod-manager.zip`** from **[viper-mods.com/download](https://viper-mods.com/download)** or the **[Latest Release](https://github.com/viper-community/viper-mod-manager/releases/latest)** and extract it.
   *(The zip contains only `install.bat`, `update.bat`, and `README.txt` — never a bundled `.exe`.)*
2. Double-click **`install.bat`** *(no admin rights needed)*.
   - Downloads and SHA-256 verifies `viper-mod-manager.exe` into `%LOCALAPPDATA%\VIper`.
   - Seamlessly migrates existing `viper.exe` installs while preserving all mods, saves, and settings.
   - Installs the VIper Framework loader (`viper_asi.dll` / `xinput1_4.dll` / `version.dll` + `viper_core.dll`) into every detected runtime without modifying your game files.
   - Adds a **"VIper Mod Manager"** shortcut to your Desktop and Start Menu.
3. Launch GTA VI normally through your emulator — press **`F4`** or **`M`** for the Trainer, or **`F10` / `Ctrl+R`** for the in-game VIper Mod Manager overlay.

---

## Popular GTA VI (GTA 6) Mod Categories

Browse all **216+ verified free GTA 6 PC mods** inside the app or online at **[viper-mods.com/mods](https://viper-mods.com/mods)**:

| Category | Highlights | Browse |
|---|---|---|
| **Trainers & Mod Menus** | Bundled VIper `F4` Trainer, Epoch Menu, vehicle/ped/prop spawners & teleports | [Trainers](https://viper-mods.com/mods/category/trainers) |
| **Appearance, Outfits & Models** | Model Replacement (`.glb`/`.vrm` + 350+ story characters), Appearance Menu, Outfit Tools | [Appearance](https://viper-mods.com/mods/category/appearance) |
| **VR & First-Person Camera** | VIper VR (OpenXR + VR Motion Controls), First Person View, FPV Drone, Snapmatic | [VR & Camera](https://viper-mods.com/mods/category/vr-camera) |
| **Co-op & Multiplayer** | Couch Co-op and community multiplayer built directly into VIper | [Multiplayer](https://viper-mods.com/mods/category/multiplayer) |
| **Vehicles & Aircraft** | Manual Transmission, steering wheel & pedals, aircraft tools, garages | [Vehicles](https://viper-mods.com/mods/category/vehicles) |
| **Roleplay, Police & Gameplay** | Leonida First Response (LFR), Safehouses, Prison Life, Fight Club, Weather Fix | [Roleplay](https://viper-mods.com/mods/category/roleplay) |
| **Music, Controls & FPS** | Spotify Radio, Vicefy, DualSense adaptive triggers, FPS Boosters, Leonida Atlas | [All Mods](https://viper-mods.com/mods) |

---

## Controls

| Action | Keyboard | Controller (Xbox / PlayStation) |
|---|---|---|
| Open / close In-Game Mod Manager Overlay | **`F10`** or **`Ctrl+R`** | Configurable in Key Bindings |
| Open / close VIper Trainer | **`F4`** or **`M`** | **`View + D-pad down`** |
| Open other installed mod menus | **`F5`–`F12`** *(auto-assigned)* | Custom chord per mod |
| Navigate / Select / Back | **Arrows** (or **Num `8`/`2`/`4`/`6`**) · **`Enter`** · **`Backspace`** | **D-pad** · **`A`** / **`B`** |
| Bind highlighted Trainer row to a key | **`Insert`** | **Hold `Y`** (`Triangle`) |

---

## Supported Runtimes & Coexistence

Works automatically across **Darner**, **LARP / LARP-AMD / LarpCity**, **Clancy**, **ReVIctory**, **FoxHound**, **VIctory / VIctory-NVIDIA / VIctory-xmem**, **VODKA / VODKA Launcher**, **Ocean Drive**, **Aura**, **Vesper**, and **DILIH** on offline Xbox Series build **1.0.2.1** (`game_scarlett_master.exe`), with built-in **VISE coexistence** (`version.dll` proxy fallback when `xinput1_4.dll` is already in use).

---

## FAQ & Safety

- **Is VIper safe and open source?** Yes. Both VIper Mod Manager and VIper Framework are open source (GPL-3.0+), every catalog update is **Ed25519-signed** with **SHA-256** checksums, and mods are verified against strict x64 PE invariants before going live. See the **[GTA 6 Modding Safety Guide](https://viper-mods.com/gta-6-modding-safety)**.
- **Why does Windows SmartScreen warn when launching an unsigned `.exe`?** Click **More info → Run anyway** (or build directly from this repository).
- **Does VIper work on PS5 or Xbox Series consoles?** No — GTA VI mods, trainers, and mod menus only work on PC builds in offline story mode.

---

## Repository Layout

| Path | Description |
|---|---|
| `crates/viper-play` | `viper-mod-manager.exe`: React/WebView2 desktop app, `--overlay` in-game UI, `--attach`, runtime manager, saves sync, profiles, accounts |
| `crates/viper-patch` | Runtime loader installer, Ed25519-signed mod store client, self-updater, rollback & A/B rollout |
| `crates/viper-release` | Maintainer signing & manifest tool (`update-v1.toml`, `store-v1.toml`) |
| `packaging/zip/` | AV-safe `install.bat`, `update.bat`, `README.txt` templates for `viper-mod-manager.zip` |
| `store/` | Marketplace metadata (`mods.toml`) |
| `hosting/` | `viper-mods.com` web & API server |
| `framework.toml` | Pinned **[`viper-community/viper`](https://github.com/viper-community/viper)** framework release version & contract |

## Building from Source

```sh
# 1. Build the companion framework DLLs (or download from viper-community/viper releases) and set VIPER_FRAMEWORK_DIR:
export VIPER_FRAMEWORK_DIR=/path/to/viper/dist

# 2. Test and build VIper Mod Manager:
cargo test --workspace
cargo build --release -p viper-play --bin viper-mod-manager
```

---

## Guides & Ecosystem

- **[viper-mods.com](https://viper-mods.com)** · **[Install Guide](https://viper-mods.com/gta-6-mods-install-guide)** · **[GTA 6 Trainer](https://viper-mods.com/gta-6-trainer)** · **[GTA 6 Mod Menu](https://viper-mods.com/gta-6-mod-menu)** · **[GTA 6 VR Mod](https://viper-mods.com/gta-6-vr-mod)** · **[Co-op & Multiplayer](https://viper-mods.com/gta-6-coop-multiplayer)** · **[Modding Tools](https://viper-mods.com/gta-6-modding-tools)**
- **[VIper Framework & Rust SDK](https://github.com/viper-community/viper)** · **[Official Mod Template](https://github.com/viper-mods/mod-template)** · **[`github.com/viper-mods`](https://github.com/viper-mods)** · **[GitHub Discussions](https://github.com/viper-community/viper-mod-manager/discussions)** · **[Discord](https://discord.gg/4hbkVNgXy)** · **[Fluxer](https://fluxer.gg/UBSYJ8Tg)**

---

**Legal Notice:** VIper is built strictly for offline, single-player use and contains no game binaries, assets, dumps, or keys. Use only game files you legally own. Not affiliated with Rockstar Games or Take-Two Interactive. Licensed under **[GPL-3.0-or-later](LICENSE)**.
