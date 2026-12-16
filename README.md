<div align="center">

<img src="media/portwatch/icon.png" alt="VIper Mod Manager logo" width="96" />

# VIper Mod Manager

### The desktop mod manager, in-game overlay & 60+ mod marketplace for GTA VI

[![Release](https://img.shields.io/github/v/release/viper-community/viper-mod-manager?style=for-the-badge&color=00a2ed)](https://github.com/viper-community/viper-mod-manager/releases)
[![Framework](https://img.shields.io/badge/VIper_Framework-Loader_%26_Rust_SDK-8a2be2?style=for-the-badge)](https://github.com/viper-community/viper)
[![Website](https://img.shields.io/badge/viper--mods.com-download-ff3e8a?style=for-the-badge)](https://github.com/viper-community/viper-mod-manager/releases/latest/download/viper-mod-manager.zip)
[![License](https://img.shields.io/badge/license-GPL--3.0%2B-blue?style=for-the-badge)](LICENSE)
[![Discord](https://img.shields.io/badge/Discord-join-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/4hbkVNgXy)

<p>
  <img src="media/trainer-menu.jpg" alt="VIper Trainer menu running in GTA VI" width="100%" />
</p>

<p>
  <img src="media/portwatch/marketplace.jpg" alt="VIper Mod Marketplace — 60+ signed GTA VI mods" width="100%" />
</p>

<p>
  <img src="media/portwatch/launcher.jpg" alt="VIper Mod Manager — managed runtimes, Performance Mode, unified saves" width="100%" />
</p>

**[Download (`viper-mod-manager.zip`)](https://github.com/viper-community/viper-mod-manager/releases/latest/download/viper-mod-manager.zip)** · **[Mod Marketplace (60+ Mods)](https://viper-mods.com/mods)** · **[Standalone Framework & SDK](https://github.com/viper-community/viper)** · **[Discord](https://discord.gg/4hbkVNgXy)**

</div>

---

**VIper Mod Manager** (`viper-mod-manager.exe`) is the desktop app and in-game overlay built on top of the open-source **[VIper Framework](https://github.com/viper-community/viper)**, giving GTA VI PC players a 1-click experience across Darner, LARP, Clancy, ReVIctory, FoxHound, VIctory, VODKA, and Ocean Drive without ever modifying your game `.exe`.

---

# Is This The Project You Are Looking For?

| Who you are | Where to go |
|---|---|
| **I am a player who wants to install VIper mods** | **This is the repo for you!** |
| **I am a developer who wants to make VIper mods** | Visit the **[VIper Framework repo](https://github.com/viper-community/viper)** |

---

## Features

- **60+ Mod Marketplace:** One-click install, Ed25519-signed index & SHA-256 verification, instant updates, and automatic rollback (`mods/.backups/`).
- **In-Game Overlay (`F10` / `Ctrl+R`):** Install, toggle, configure, and hot-reload mods live without leaving the game (via `\\.\pipe\VIperCore-<pid>` IPC).
- **Custom `.ui.html` Mod Settings & Key Bindings:** Visual config pages, toggleable Reserved Keys, automatic non-clashing `F5`–`F12` bindings, and profiles.
- **Unified Saves & Managed Runtimes:** Keeps saves synced across every runtime, automatic `version.dll` proxy fallback when `xinput1_4.dll` is in use, Performance Mode presets, VISE coexistence, and 3D Web Phone surface supervision.
- **Creator Tools & Accounts:** Built-in Mod Upload, My Mods tracking, and 29 languages.

> **Prefer a minimal, zero-UI install with no Mod Manager?**
> Use the standalone **[VIper Framework](https://github.com/viper-community/viper)** (`viper-framework.zip`) instead.

---

## How To Install

1. Download **`viper-mod-manager.zip`** from **[viper-mods.com/download](https://viper-mods.com/download)** or the [Releases](https://github.com/viper-community/viper-mod-manager/releases) page and extract it.
   *(The zip contains only `install.bat`, `update.bat`, and `README.txt` — never a bundled `.exe`.)*
2. Double-click **`install.bat`** *(no admin rights needed)*.
   - Downloads and SHA-256 verifies `viper-mod-manager.exe` into `%LOCALAPPDATA%\VIper`.
   - Seamlessly migrates existing `viper.exe` installs while preserving all mods, saves, and settings.
   - Installs the VIper Framework loader (`viper_asi.dll` / `xinput1_4.dll` / `version.dll` + `viper_core.dll`) into every detected runtime.
   - Adds a **"VIper Mod Manager"** shortcut to your Desktop and Start Menu.
3. Launch GTA VI normally through your emulator — press **`F4`** for the Trainer or **`F10` / `Ctrl+R`** for the in-game VIper Mod Manager overlay.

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
