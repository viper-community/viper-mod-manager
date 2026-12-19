//! The `mods` folder: every `*.dll` in `<VIper folder>/mods` (`%LOCALAPPDATA%\VIper\mods`, see
//! [`crate::loader::home`]) is loaded into the game by `viper_core.dll`, whatever runtime runs it.
//!
//! Installing a mod is putting its DLL there (by hand, or with the [store](crate::store)); removing
//! it is deleting it. A mod's settings sit next to it as `<name>.toml` (the loader hands them to
//! the mod). Mods load in file-name order (case-insensitive), which is also the order they see each
//! hook call in. Every function takes the folder the `mods` folder is in (the VIper folder; tests
//! pass a temporary one).

use std::path::{Path, PathBuf};

use crate::easy;

/// The folder, relative to the VIper folder.
pub const MODS_DIR: &str = "mods";

/// `<base>/mods`.
pub fn dir(game_dir: &Path) -> PathBuf {
    game_dir.join(MODS_DIR)
}

/// The paths of the mod DLLs in `<game_dir>/mods`, in link order (not in subfolders).
pub fn scan_files(game_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let d = dir(game_dir);
    let rd = match std::fs::read_dir(&d) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("cannot list {}: {e}", d.display())),
    };
    let mut paths: Vec<PathBuf> = rd
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dll")))
        .filter(|p| !p.file_name().unwrap_or_default().to_string_lossy().starts_with('.'))
        .collect();
    paths.sort_by_key(|p| p.file_name().unwrap_or_default().to_string_lossy().to_lowercase());
    Ok(paths)
}

/// Whether `dll` is a native (non-VIper) DLL: a 32-bit PE, or a 64-bit one with an entry point and
/// no `VIPER_LINK` export (a LARP mod, an ASI plugin, a proxy DLL dropped into the wrong folder).
/// The loader never loads such a file; the launcher shows it as not a VIper mod.
pub fn is_native_dll(dll: &[u8]) -> bool {
    let u16_at = |o: usize| dll.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]]));
    let u32_at = |o: usize| dll.get(o..o + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]));
    if u16_at(0) == Some(0x5A4D) {
        if let Some(nt) = u32_at(0x3C).map(|v| v as usize) {
            if u32_at(nt) == Some(0x4550) && u16_at(nt + 24) == Some(0x10B) {
                return true;
            }
        }
    }
    let Ok(pe) = crate::pe::Pe::parse(dll) else { return false };
    pe.entry != 0 && pe.exports(dll).is_ok_and(|e| !e.iter().any(|(n, _)| n == viper_layout::LINK_EXPORT))
}

/// File name the built-in K&M mod gets in the mods folder.
pub const BUILT_IN_KBM_FILE: &str = "viper_kbm.dll";
const BUILT_IN_KBM_UI_FILE: &str = "viper_kbm.ui.html";

/// Where the SHA-256 (and version) of the K&M copy VIper last put in the folder is kept.
const BUILT_IN_KBM_STATE: &str = ".built-in-kbm.sha256";

/// Removes stale `*.download` temp files left behind in `mods/` by interrupted or failed installs.
fn cleanup_stale_downloads(mods_dir: &Path) {
    let Ok(entries) = std::fs::read_dir(mods_dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("download")) {
            let _ = std::fs::remove_file(&p);
        }
    }
}

/// Keeps `mods/viper_kbm.dll` (with its `.ui.html` file) and the hot-reload host up to date with
/// the copies built into this program: creates them on first start, self-heals missing or corrupt
/// copies (while respecting `*.dll.disabled`), cleans stale `*.download` files, and replaces
/// untouched copies VIper or the Marketplace put there earlier.
pub fn seed(game_dir: &Path) -> Result<bool, String> {
    cleanup_stale_downloads(&dir(game_dir));
    let kbm = seed_kbm(game_dir)?;
    let host = seed_hot_loader(game_dir)?;
    Ok(kbm || host)
}

#[derive(serde::Deserialize)]
struct MarketplaceRecordMeta {
    #[serde(default)]
    version: String,
    #[serde(default)]
    sha256: String,
}

#[derive(serde::Deserialize)]
struct MarketplaceStateMeta {
    #[serde(default)]
    installed: std::collections::BTreeMap<String, MarketplaceRecordMeta>,
}

/// Returns the Marketplace-recorded version for an on-disk DLL matching `sha256` (if any).
fn marketplace_version_for_hash(mods_dir: &Path, sha256: &str) -> Option<String> {
    let text = std::fs::read_to_string(mods_dir.join(".viper-marketplace.json")).ok()?;
    let state: MarketplaceStateMeta = serde_json::from_str(&text).ok()?;
    state
        .installed
        .values()
        .find(|r| !r.sha256.is_empty() && r.sha256.eq_ignore_ascii_case(sha256))
        .map(|r| r.version.clone())
}

/// Returns the signed-store-recorded version for an on-disk DLL matching `sha256` (if any).
fn store_version_for_hash(game_dir: &Path, sha256: &str) -> Option<String> {
    let state = crate::store::State::load(game_dir).ok()?;
    state
        .installed
        .values()
        .find(|i| !i.sha256.is_empty() && i.sha256.eq_ignore_ascii_case(sha256))
        .map(|i| i.version.clone())
}

/// Parses `.built-in*.sha256`: either legacy `"<sha256>"` or `"<sha256> <version>"`.
fn parse_built_in_state(text: &str) -> Option<(&str, Option<&str>)> {
    let mut parts = text.split_whitespace();
    let hash = parts.next()?;
    let version = parts.next();
    Some((hash, version))
}

struct BuiltInSpec<'a> {
    dll_file: &'a str,
    ui_file: &'a str,
    state_file: &'a str,
    bundled_dll: &'a [u8],
    bundled_version: &'a str,
    /// Settings page kept identical to the bundled one whenever the DLL is the bundled copy.
    bundled_ui: Option<&'a str>,
}

fn seed_built_in(game_dir: &Path, spec: &BuiltInSpec<'_>) -> Result<bool, String> {
    use crate::signed::{is_newer, sha256_hex};
    let d = dir(game_dir);
    let file = d.join(spec.dll_file);
    let disabled = d.join(format!("{}.disabled", spec.dll_file));
    let ui_file = d.join(spec.ui_file);
    let state = d.join(spec.state_file);
    let now = sha256_hex(spec.bundled_dll);
    let state_value = format!("{now} {}", spec.bundled_version);
    let write = || -> Result<bool, String> {
        std::fs::create_dir_all(&d).map_err(|e| crate::fetch::format_io_error("cannot create", &d, &e))?;
        // A working copy being replaced is kept for rollback (a corrupt one is not worth keeping).
        if let Some(have) = std::fs::read(&file).ok().filter(|b| b.len() >= 4096 && b.starts_with(b"MZ")) {
            let sha = sha256_hex(&have);
            let version = marketplace_version_for_hash(&d, &sha)
                .or_else(|| store_version_for_hash(game_dir, &sha))
                .or_else(|| {
                    let t = std::fs::read_to_string(&state).ok()?;
                    let (h, v) = parse_built_in_state(&t)?;
                    h.eq_ignore_ascii_case(&sha).then(|| v.map(str::to_string)).flatten()
                })
                .unwrap_or_default();
            crate::rollback::keep_before_replace(
                game_dir,
                spec.dll_file,
                &now,
                crate::rollback::Label { version: &version, id: "", replaced_by: "" },
                |l| eprintln!("{l}"),
            );
        }
        crate::fetch::write_atomic(&file, spec.bundled_dll)?;
        if let Some(ui) = spec.bundled_ui {
            let _ = crate::fetch::write_atomic(&ui_file, ui.as_bytes());
        }
        crate::fetch::write_atomic(&state, state_value.as_bytes())?;
        Ok(true)
    };
    if !d.exists() {
        return write();
    }
    // If intentionally disabled via VIper (`<name>.dll.disabled`), respect that.
    if !file.exists() {
        if disabled.exists() {
            return Ok(false);
        }
        // Self-heal when never seeded OR deleted/missing after a failed install.
        return write();
    }
    let Ok(bytes) = std::fs::read(&file) else { return write() };
    // Self-heal truncated or corrupt DLLs (e.g. from an interrupted download).
    if bytes.len() < 4096 || !bytes.starts_with(b"MZ") {
        return write();
    }
    let have = sha256_hex(&bytes);
    // Rolled back by the player: held where it is until they unpin it.
    if have != now && crate::rollback::pinned(game_dir, spec.dll_file).is_some() {
        return Ok(false);
    }
    if have == now {
        if let Some(ui) = spec.bundled_ui {
            if std::fs::read_to_string(&ui_file).ok().as_deref() != Some(ui) {
                let _ = crate::fetch::write_atomic(&ui_file, ui.as_bytes());
            }
        }
        if std::fs::read_to_string(&state).map_or(true, |s| s.trim() != state_value) {
            crate::fetch::write_atomic(&state, state_value.as_bytes())?;
        }
        return Ok(false);
    }
    // Never downgrade a Marketplace-installed copy: only overwrite when the bundled DLL
    // is strictly newer than the installed Marketplace version.
    if let Some(mp_ver) = marketplace_version_for_hash(&d, &have) {
        if is_newer(spec.bundled_version, &mp_ver) {
            return write();
        }
        return Ok(false);
    }
    // Same protection for signed-store installs (`.store.toml`).
    if let Some(store_ver) = store_version_for_hash(game_dir, &have) {
        if is_newer(spec.bundled_version, &store_ver) {
            return write();
        }
        return Ok(false);
    }
    // Previously seeded by VIper (`.built-in*.sha256`): upgrade if legacy (unversioned), if the
    // bundled version is strictly newer, or if it is the same version with other bytes (the record
    // says VIper put that copy there, so it can't be the player's build); never downgrade a newer
    // seeded copy.
    if let Ok(state_text) = std::fs::read_to_string(&state) {
        if let Some((recorded_hash, recorded_ver)) = parse_built_in_state(&state_text) {
            if recorded_hash.eq_ignore_ascii_case(&have) {
                if recorded_ver.is_none_or(|v| !is_newer(v, spec.bundled_version)) {
                    return write();
                }
                return Ok(false);
            }
        }
    }
    // A build VIper replaced earlier and the player rolled back to (and has since unpinned): one
    // of ours, so a newer bundled copy follows it again.
    if let Some(b) = crate::rollback::list(game_dir, spec.dll_file)
        .into_iter()
        .find(|b| b.sha256.eq_ignore_ascii_case(&have) && b.version != "unknown")
    {
        return if is_newer(spec.bundled_version, &b.version) { write() } else { Ok(false) };
    }
    Ok(false) // the player's own build
}

fn seed_kbm(game_dir: &Path) -> Result<bool, String> {
    let Some(dll) = easy::default_kbm_mod() else { return Ok(false) };
    let bundled_version = easy::default_kbm_version().unwrap_or(env!("CARGO_PKG_VERSION"));
    seed_built_in(
        game_dir,
        &BuiltInSpec {
            dll_file: BUILT_IN_KBM_FILE,
            ui_file: BUILT_IN_KBM_UI_FILE,
            state_file: BUILT_IN_KBM_STATE,
            bundled_dll: dll,
            bundled_version,
            bundled_ui: easy::default_kbm_ui(),
        },
    )
}

/// The version of VIper's own K&M copy (`viper_kbm.dll`) in the mods folder: the copy built into
/// this program, or one the Marketplace or the store put there (by its recorded SHA-256), or one an
/// earlier VIper seeded. A missing copy counts as the bundled one ([`seed`] puts it there on the
/// next start). `None` for any other file, a disabled copy, or the player's own build. The K&M is
/// never updated from the store: the store's `viper_kbm.dll` entry is a separate fork.
pub fn built_in_version(game_dir: &Path, dll_file: &str) -> Option<String> {
    if !dll_file.eq_ignore_ascii_case(BUILT_IN_KBM_FILE) {
        return None;
    }
    let bundled_version = easy::default_kbm_version().unwrap_or(env!("CARGO_PKG_VERSION"));
    managed_built_in_version(
        game_dir,
        BUILT_IN_KBM_FILE,
        BUILT_IN_KBM_STATE,
        easy::default_kbm_mod(),
        bundled_version,
    )
}

/// [`built_in_version`] for `dll_file`, whose seeding state is in `state_file`. `bundled_dll` is the
/// copy built into this program (if any); `bundled_version` is what a copy [`seed`] replaces on the
/// next start shows.
fn managed_built_in_version(
    game_dir: &Path,
    dll_file: &str,
    state_file: &str,
    bundled_dll: Option<&[u8]>,
    bundled_version: &str,
) -> Option<String> {
    use crate::signed::sha256_hex;
    let d = dir(game_dir);
    let bytes = match std::fs::read(d.join(dll_file)) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if d.join(format!("{dll_file}.disabled")).exists() {
                return None;
            }
            return Some(bundled_version.to_string());
        }
        Err(_) => return None,
    };
    if bytes.len() < 4096 || !bytes.starts_with(b"MZ") {
        return Some(bundled_version.to_string()); // corrupt: seeding replaces it with the bundled copy
    }
    let have = sha256_hex(&bytes);
    if bundled_dll.is_some_and(|dll| sha256_hex(dll) == have) {
        return Some(bundled_version.to_string());
    }
    if let Some(v) = marketplace_version_for_hash(&d, &have) {
        return Some(v);
    }
    if let Some(v) = store_version_for_hash(game_dir, &have) {
        return Some(v);
    }
    let text = std::fs::read_to_string(d.join(state_file)).ok()?;
    let (hash, v) = parse_built_in_state(&text)?;
    if !hash.eq_ignore_ascii_case(&have) {
        return None; // the player's own build
    }
    Some(match v {
        // A newer copy an earlier VIper seeded stays; without a bundled copy nothing replaces it.
        Some(v) if bundled_dll.is_none() || crate::signed::is_newer(v, bundled_version) => v.to_string(),
        // Legacy (unversioned) or not newer than the bundled copy: seeding replaces it.
        _ => bundled_version.to_string(),
    })
}

/// File name of the hot-reload host (`mods/hotload`, built into this patcher).
pub const HOT_LOADER_FILE: &str = "viper_hotload.dll";

/// `<base>/hotreload`: the mods in it are loaded while the game runs, and reloaded when they
/// change (`viper::hot`, `docs/hot-reload.md`). Hot reload is on while the folder exists.
pub fn hot_dir(game_dir: &Path) -> PathBuf {
    game_dir.join(viper_layout::HOT_DIR)
}

/// Puts the host mod built into this launcher into the mods folder (it shows the startup notice
/// in the game, and is the hot-reload host while the `hotreload` folder exists), or brings an
/// older copy up to date. One the player switched off (`.disabled`) stays off. The loader leaves
/// out a mod the hot-reload folder also has, so none runs twice. Returns whether it wrote the host.
pub fn seed_hot_loader(game_dir: &Path) -> Result<bool, String> {
    let host = dir(game_dir).join(HOT_LOADER_FILE);
    let Some(dll) = easy::hot_loader() else { return Ok(false) };
    if host.with_extension("dll.disabled").is_file() || std::fs::read(&host).is_ok_and(|b| b == dll) {
        return Ok(false);
    }
    std::fs::create_dir_all(dir(game_dir)).map_err(|e| format!("cannot create {}: {e}", dir(game_dir).display()))?;
    std::fs::write(&host, dll).map_err(|e| format!("cannot write {}: {e}", host.display()))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("viper-mods-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join(MODS_DIR)).unwrap();
        d
    }

    #[test]
    fn the_built_in_copy_follows_updates_unless_changed() {
        let Some(dll) = easy::default_kbm_mod() else { return };
        let d = std::env::temp_dir().join(format!("viper-mods-test-seed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let file = dir(&d).join(BUILT_IN_KBM_FILE);
        assert!(seed(&d).unwrap(), "first start creates it");
        assert_eq!(std::fs::read(&file).unwrap(), dll);
        assert!(!seed(&d).unwrap(), "nothing to do");
        // An older built-in copy, recorded as ours: replaced.
        std::fs::write(&file, b"older kbm").unwrap();
        std::fs::write(dir(&d).join(BUILT_IN_KBM_STATE), crate::signed::sha256_hex(b"older kbm")).unwrap();
        assert!(seed(&d).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), dll);
        // The player's own valid PE build: kept.
        let custom = fake_pe(b"my kbm");
        std::fs::write(&file, &custom).unwrap();
        assert!(!seed(&d).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), custom);
        // Corrupt / truncated DLL + stale .download file: self-healed and cleaned up.
        let stale = dir(&d).join("viper_kbm.dll.download");
        std::fs::write(&stale, b"partial").unwrap();
        std::fs::write(&file, b"corrupt").unwrap();
        assert!(seed(&d).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), dll);
        assert!(!stale.exists());
        // Accidentally deleted (without .disabled): self-healed.
        std::fs::remove_file(&file).unwrap();
        assert!(seed(&d).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), dll);
        // Intentionally disabled via VIper (.disabled): stays disabled.
        let disabled = dir(&d).join(format!("{BUILT_IN_KBM_FILE}.disabled"));
        std::fs::rename(&file, &disabled).unwrap();
        assert!(!seed(&d).unwrap());
        assert!(!file.exists());
        assert!(disabled.exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// Seeding no longer puts any other mod in the folder; a copy of a mod an earlier VIper seeded
    /// is an ordinary mod and left as it is.
    #[test]
    fn seed_leaves_other_mods_alone() {
        let d = tmp("others");
        let other = dir(&d).join("viper_trainer.dll");
        let bytes = fake_pe(b"seeded-by-an-earlier-viper");
        std::fs::write(&other, &bytes).unwrap();
        std::fs::write(dir(&d).join(".built-in.sha256"), crate::signed::sha256_hex(&bytes)).unwrap();
        seed(&d).unwrap();
        assert_eq!(std::fs::read(&other).unwrap(), bytes);
        assert_eq!(built_in_version(&d, "viper_trainer.dll"), None);
        assert_eq!(built_in_version(&d, "viper_other.dll"), None);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn host_mod_seeded_and_kept_current() {
        let d = tmp("hot");
        let Some(dll) = easy::hot_loader() else {
            assert!(!seed_hot_loader(&d).unwrap(), "no host built in");
            return;
        };
        assert!(seed_hot_loader(&d).unwrap(), "seeded without a hotreload folder");
        assert!(!seed_hot_loader(&d).unwrap(), "already current");
        let host = dir(&d).join(HOT_LOADER_FILE);
        std::fs::write(&host, b"older host").unwrap();
        assert!(seed_hot_loader(&d).unwrap(), "an older copy is replaced");
        assert_eq!(std::fs::read(&host).unwrap(), dll);
        std::fs::rename(&host, host.with_extension("dll.disabled")).unwrap();
        assert!(!seed_hot_loader(&d).unwrap(), "switched off stays off");
        assert!(!host.exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn no_folder_is_no_mods() {
        let d = std::env::temp_dir().join("viper-mods-test-none-at-all");
        assert!(scan_files(&d).unwrap().is_empty());
    }

    fn fake_pe(tag: &[u8]) -> Vec<u8> {
        let mut buf = vec![0u8; 4096];
        buf[0] = b'M';
        buf[1] = b'Z';
        let n = tag.len().min(buf.len() - 2);
        buf[2..2 + n].copy_from_slice(&tag[..n]);
        buf
    }

    fn write_marketplace_record(mods_dir: &Path, id: &str, file: &str, version: &str, bytes: &[u8]) {
        let sha = crate::signed::sha256_hex(bytes);
        let json =
            format!(r#"{{"installed":{{"{id}":{{"file":"{file}","name":"Keyboard and Mouse","version":"{version}","sha256":"{sha}"}}}}}}"#);
        std::fs::write(mods_dir.join(".viper-marketplace.json"), json).unwrap();
    }

    fn kbm_spec<'a>(dll: &'a [u8], version: &'a str) -> BuiltInSpec<'a> {
        BuiltInSpec {
            dll_file: BUILT_IN_KBM_FILE,
            ui_file: BUILT_IN_KBM_UI_FILE,
            state_file: BUILT_IN_KBM_STATE,
            bundled_dll: dll,
            bundled_version: version,
            bundled_ui: Some("<html>kbm</html>"),
        }
    }

    #[test]
    fn seed_missing_and_corrupt_dlls() {
        let d = std::env::temp_dir().join(format!("viper-mods-test-missing-corrupt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let bundled = fake_pe(b"kbm-0.2.38");
        let spec = kbm_spec(&bundled, "0.2.38");
        let file = dir(&d).join(BUILT_IN_KBM_FILE);

        // Missing folder & DLL -> seeded.
        assert!(seed_built_in(&d, &spec).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), bundled);
        assert!(!seed_built_in(&d, &spec).unwrap(), "second run is a no-op");

        // Missing DLL (deleted) -> self-healed.
        std::fs::remove_file(&file).unwrap();
        assert!(seed_built_in(&d, &spec).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), bundled);

        // Truncated (< 4096 bytes) -> self-healed.
        std::fs::write(&file, b"MZshort").unwrap();
        assert!(seed_built_in(&d, &spec).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), bundled);

        // Non-MZ (>= 4096 bytes) -> self-healed.
        std::fs::write(&file, vec![0x90u8; 4096]).unwrap();
        assert!(seed_built_in(&d, &spec).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), bundled);

        // A changed settings page is put back to the bundled one.
        let ui = dir(&d).join(BUILT_IN_KBM_UI_FILE);
        std::fs::write(&ui, "<html>old</html>").unwrap();
        assert!(!seed_built_in(&d, &spec).unwrap());
        assert_eq!(std::fs::read_to_string(&ui).unwrap(), "<html>kbm</html>");

        std::fs::remove_dir_all(&d).unwrap();
    }

    /// VIper's own seeded copy (its hash is in the record) at the bundled version but with other
    /// bytes is replaced; a newer seeded copy is still kept.
    #[test]
    fn seed_replaces_its_own_copy_at_the_same_version_with_other_bytes() {
        let d = tmp("same-version-seed");
        let m = dir(&d);
        let file = m.join(BUILT_IN_KBM_FILE);
        let old = fake_pe(b"kbm-0.2.42-a");
        let new = fake_pe(b"kbm-0.2.42-b");
        assert!(seed_built_in(&d, &kbm_spec(&old, "0.2.42")).unwrap());
        assert!(seed_built_in(&d, &kbm_spec(&new, "0.2.42")).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), new);
        // Seeded 0.2.44 is not replaced by a launcher bundling 0.2.42.
        let newer = fake_pe(b"kbm-0.2.44");
        assert!(seed_built_in(&d, &kbm_spec(&newer, "0.2.44")).unwrap());
        assert!(!seed_built_in(&d, &kbm_spec(&new, "0.2.42")).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), newer);
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// A newer bundled copy keeps the one it replaces for rollback; a rolled-back (pinned) copy
    /// is not seeded over.
    #[test]
    fn seed_keeps_the_replaced_copy_and_respects_a_pin() {
        let d = tmp("seed-rollback");
        let file = dir(&d).join(BUILT_IN_KBM_FILE);
        let old = fake_pe(b"kbm-0.2.40");
        let new = fake_pe(b"kbm-0.2.41");
        assert!(seed_built_in(&d, &kbm_spec(&old, "0.2.40")).unwrap());
        assert!(seed_built_in(&d, &kbm_spec(&new, "0.2.41")).unwrap());
        let kept = crate::rollback::list(&d, BUILT_IN_KBM_FILE);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].version, "0.2.40");
        crate::rollback::restore(&d, BUILT_IN_KBM_FILE, &kept[0].sha256, "0.2.41").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), old);
        let newer = fake_pe(b"kbm-0.2.42");
        assert!(!seed_built_in(&d, &kbm_spec(&newer, "0.2.42")).unwrap(), "pinned: left alone");
        assert_eq!(std::fs::read(&file).unwrap(), old);
        crate::rollback::unpin(&d, BUILT_IN_KBM_FILE).unwrap();
        assert!(seed_built_in(&d, &kbm_spec(&newer, "0.2.42")).unwrap());
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// An unversioned copy an older VIper seeded shows the bundled version (seeding replaces it on
    /// the next Play).
    #[test]
    fn legacy_seeded_copy_shows_the_bundled_version() {
        let d = tmp("legacy-display");
        let m = dir(&d);
        let legacy = fake_pe(b"kbm-from-0.2.24");
        let bundled = fake_pe(b"kbm-0.2.43");
        std::fs::write(m.join(BUILT_IN_KBM_FILE), &legacy).unwrap();
        std::fs::write(m.join(BUILT_IN_KBM_STATE), crate::signed::sha256_hex(&legacy)).unwrap();
        let v = managed_built_in_version(&d, BUILT_IN_KBM_FILE, BUILT_IN_KBM_STATE, Some(&bundled), "0.2.43");
        assert_eq!(v.as_deref(), Some("0.2.43"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn seed_upgrades_older_and_never_downgrades_newer_marketplace() {
        let d = tmp("semver");
        let m = dir(&d);
        let file = m.join(BUILT_IN_KBM_FILE);

        let dll_38 = fake_pe(b"kbm-0.2.38");
        let dll_39 = fake_pe(b"kbm-0.2.39-marketplace");
        let dll_39_hotfix = fake_pe(b"kbm-0.2.39-hotfix");
        let dll_40 = fake_pe(b"kbm-0.2.40-bundled");

        // 1. Seed 0.2.38 initially.
        assert!(seed_built_in(&d, &kbm_spec(&dll_38, "0.2.38")).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), dll_38);

        // 2. Marketplace updates on-disk DLL to 0.2.39.
        std::fs::write(&file, &dll_39).unwrap();
        write_marketplace_record(&m, "keyboard-and-mouse-settings", BUILT_IN_KBM_FILE, "0.2.39", &dll_39);

        // Launching with older viper.exe (bundled 0.2.38) MUST NOT downgrade 0.2.39!
        assert!(!seed_built_in(&d, &kbm_spec(&dll_38, "0.2.38")).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), dll_39);

        // Same-version Marketplace hotfix (0.2.39 on disk vs different 0.2.39 bundled) MUST NOT be overwritten!
        std::fs::write(&file, &dll_39_hotfix).unwrap();
        write_marketplace_record(&m, "keyboard-and-mouse-settings", BUILT_IN_KBM_FILE, "0.2.39", &dll_39_hotfix);
        assert!(!seed_built_in(&d, &kbm_spec(&dll_39, "0.2.39")).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), dll_39_hotfix);

        // 3. Upgrading viper.exe to a strictly newer bundled version (0.2.40 > 0.2.39) DOES upgrade.
        assert!(seed_built_in(&d, &kbm_spec(&dll_40, "0.2.40")).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), dll_40);

        // 4. Running an older viper.exe (0.2.38) after 0.2.40 was seeded MUST NOT downgrade via the state file!
        assert!(!seed_built_in(&d, &kbm_spec(&dll_38, "0.2.38")).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), dll_40);

        // 5. Legacy unversioned state file (from older viper.exe) upgrades cleanly.
        let legacy_old = fake_pe(b"kbm-legacy-old");
        std::fs::write(&file, &legacy_old).unwrap();
        std::fs::write(m.join(BUILT_IN_KBM_STATE), crate::signed::sha256_hex(&legacy_old)).unwrap();
        assert!(seed_built_in(&d, &kbm_spec(&dll_40, "0.2.40")).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), dll_40);

        std::fs::remove_dir_all(&d).unwrap();
    }

    /// A store copy newer than the bundled one (recorded by `.viper-marketplace.json` or the signed
    /// store's `.store.toml`) is kept by every later start and shows its own version; a build the
    /// player put there with no record is kept and has no built-in version.
    #[test]
    fn store_copy_newer_than_bundled_is_kept() {
        let d = tmp("store-wins");
        let m = dir(&d);
        let file = m.join(BUILT_IN_KBM_FILE);
        let bundled = fake_pe(b"kbm-0.2.39-bundled");
        let store = fake_pe(b"kbm-0.2.40-store");
        let spec = kbm_spec(&bundled, "0.2.39");
        let version = |d: &Path| managed_built_in_version(d, BUILT_IN_KBM_FILE, BUILT_IN_KBM_STATE, Some(&bundled), "0.2.39");

        // Fresh install, nothing seeded yet: the bundled version is what will be there.
        assert_eq!(version(&d).as_deref(), Some("0.2.39"));
        assert!(seed_built_in(&d, &spec).unwrap());
        assert_eq!(version(&d).as_deref(), Some("0.2.39"));

        std::fs::write(&file, &store).unwrap();
        write_marketplace_record(&m, "keyboard-and-mouse-settings", BUILT_IN_KBM_FILE, "0.2.40", &store);
        for _ in 0..3 {
            assert!(!seed_built_in(&d, &spec).unwrap(), "seeding never puts the older bundled copy back");
            assert_eq!(std::fs::read(&file).unwrap(), store);
        }
        assert_eq!(version(&d).as_deref(), Some("0.2.40"));

        // Same copy recorded by the signed store (`.store.toml`) instead: also kept, also 0.2.40.
        std::fs::remove_file(m.join(".viper-marketplace.json")).unwrap();
        let mut st = crate::store::State::default();
        st.installed.insert(
            "keyboard-and-mouse-settings".into(),
            crate::store::Installed {
                file: BUILT_IN_KBM_FILE.into(),
                version: "0.2.40".into(),
                sha256: crate::signed::sha256_hex(&store),
            },
        );
        st.save(&d).unwrap();
        assert!(!seed_built_in(&d, &spec).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), store);
        assert_eq!(version(&d).as_deref(), Some("0.2.40"));

        // A build the player put there with no record: kept.
        std::fs::remove_file(m.join(".store.toml")).unwrap();
        let own = fake_pe(b"my-own-kbm");
        std::fs::write(&file, &own).unwrap();
        assert!(!seed_built_in(&d, &spec).unwrap());
        assert_eq!(std::fs::read(&file).unwrap(), own);
        assert_eq!(version(&d), None);

        // Disabled: left alone.
        std::fs::rename(&file, m.join(format!("{BUILT_IN_KBM_FILE}.disabled"))).unwrap();
        assert_eq!(version(&d), None);
        assert!(!seed_built_in(&d, &spec).unwrap());
        assert!(!file.exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// An older VIper's K&M copy whose state record has no version shows the bundled version.
    #[test]
    fn unversioned_kbm_record_shows_the_bundled_version() {
        let d = tmp("kbm-unversioned");
        let m = dir(&d);
        let old = fake_pe(b"kbm-seeded-by-0.2.24");
        std::fs::write(m.join(BUILT_IN_KBM_FILE), &old).unwrap();
        std::fs::write(m.join(BUILT_IN_KBM_STATE), crate::signed::sha256_hex(&old)).unwrap();
        let want = easy::default_kbm_version().unwrap_or(env!("CARGO_PKG_VERSION"));
        assert_eq!(built_in_version(&d, BUILT_IN_KBM_FILE).as_deref(), Some(want));
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// A K&M copy an earlier VIper seeded shows its recorded version when this build bundles none.
    #[test]
    fn seeded_kbm_record_shows_its_version() {
        let d = tmp("kbm-recorded");
        let m = dir(&d);
        let kbm = fake_pe(b"kbm-0.1.0-bundled");
        std::fs::write(m.join(BUILT_IN_KBM_FILE), &kbm).unwrap();
        std::fs::write(m.join(BUILT_IN_KBM_STATE), format!("{} 0.1.0", crate::signed::sha256_hex(&kbm))).unwrap();
        assert_eq!(
            managed_built_in_version(&d, BUILT_IN_KBM_FILE, BUILT_IN_KBM_STATE, None, "9.9.9").as_deref(),
            Some("0.1.0")
        );
        std::fs::remove_dir_all(&d).unwrap();
    }
}
