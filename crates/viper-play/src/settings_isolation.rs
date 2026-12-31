//! Per-runtime `settings.ini` isolation inside a shared data directory.
//!
//! All GTA VI runtimes (VIctory, ReVIctory, FoxHound, Darner, LARP, VODKA, Leila, Clancy) read
//! `<data_dir>\7952987A\settings.ini` from the same data folder that holds `<data_dir>\7952987A\saves\`.
//! When two runtimes share a data folder (e.g. `%LOCALAPPDATA%\VIper\data`, or two portable VODKA
//! versions like VODKA 7 and VODKA 9 pointing at the same data folder), keys written by one runtime
//! (such as VODKA 9's `language`, `exposure`, `nvapi_cvv`, or First Person View) can break or spam
//! warnings in another runtime.
//!
//! [`SettingsGuard`] keeps game saves shared under `7952987A\saves\` while giving every managed and
//! custom runtime its own `settings.<runtime_key>.ini` snapshot:
//! - Before launch: if another runtime owned `settings.ini`, snapshots the live `settings.ini` into
//!   that previous owner's `settings.<prev>.ini` (handling both crash recovery and external launcher
//!   edits), then restores `settings.<current>.ini` into `settings.ini` (or removes `settings.ini`
//!   so a brand-new runtime starts cleanly with its own defaults).
//! - On exit (and `Drop`): snapshots the live `settings.ini` back into `settings.<current>.ini`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The game's title ID under `<data_dir>` where runtimes store `settings.ini` and `saves\`.
const TITLE_ID: &str = "7952987A";
const LIVE_SETTINGS: &str = "settings.ini";
const OWNER_MARKER: &str = "settings.viper-owner";
const PRE_ISOLATION_BACKUP: &str = "settings.pre-isolation.ini";

/// Deterministic 64-bit FNV-1a hash formatted as 8 lowercase hex characters.
fn short_hash(input: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in input.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{:08x}", (h ^ (h >> 32)) as u32)
}

/// Sanitizes a label into a safe lowercase filename token (`[a-z0-9-]`, max 32 chars).
fn sanitize_token(raw: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
        if out.len() >= 32 {
            break;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "runtime".to_string()
    } else {
        out
    }
}

/// Stable settings profile key for a managed runtime (e.g. `darner`, `larp`, `revictory`).
pub fn runtime_key_for_managed(slug: &str) -> String {
    sanitize_token(slug)
}

/// Stable, collision-free settings profile key for a runtime executable path (e.g. portable
/// VODKA 7 `vodka-BBC\vodka.exe` vs VODKA 9 `vodka-9\vodka.exe`).
pub fn runtime_key_for_exe(exe: &Path) -> String {
    let norm = std::fs::canonicalize(exe)
        .or_else(|_| std::path::absolute(exe))
        .unwrap_or_else(|_| exe.to_path_buf());
    let norm_str = norm.to_string_lossy().to_ascii_lowercase();
    let stem = exe
        .file_stem()
        .map(|s| sanitize_token(&s.to_string_lossy()))
        .unwrap_or_else(|| "runtime".to_string());
    let generic = matches!(
        stem.as_str(),
        "vodka" | "larp" | "victory" | "darner" | "leila" | "clancy" | "runtime" | "game"
    );
    let label = if generic {
        if let Some(parent) = exe
            .parent()
            .and_then(|p| p.file_name())
            .map(|n| sanitize_token(&n.to_string_lossy()))
            .filter(|p| !p.is_empty() && p != "bin" && p != "runtime")
        {
            if parent.contains(&stem) {
                parent
            } else {
                sanitize_token(&format!("{parent}-{stem}"))
            }
        } else {
            stem
        }
    } else {
        stem
    };
    format!("{label}-{}", short_hash(&norm_str))
}

/// Stable settings profile key for a custom command runtime.
pub fn runtime_key_for_custom(name: &str, exe: Option<&Path>, command: &str) -> String {
    let label = sanitize_token(name);
    let identity = match exe {
        Some(p) => {
            let norm = std::fs::canonicalize(p)
                .or_else(|_| std::path::absolute(p))
                .unwrap_or_else(|_| p.to_path_buf());
            format!("{}|{}", norm.to_string_lossy().to_ascii_lowercase(), command.trim())
        }
        None => command.trim().to_ascii_lowercase(),
    };
    format!("{label}-{}", short_hash(&identity))
}

/// Resolves the effective data directory a runtime will read `<title>\settings.ini` from,
/// honoring custom env overrides -> outer env -> runtime-specific data dir -> shared saves dir ->
/// default `%LOCALAPPDATA%\<runtime>\data`.
#[allow(clippy::too_many_arguments)]
pub fn resolve_effective_data_dir(
    primary_env_key: &str,
    custom_env_pairs: &[(String, String)],
    outer_env: &dyn Fn(&str) -> Option<OsString>,
    runtime_specific_dir: Option<&Path>,
    share_saves: bool,
    uses_shared_dir: bool,
    shared_dir: Option<&Path>,
    fallback_local_subdir: Option<&str>,
    local_app_data: Option<&Path>,
) -> Option<PathBuf> {
    if let Some((_, val)) = custom_env_pairs
        .iter()
        .rev()
        .find(|(k, v)| k.eq_ignore_ascii_case(primary_env_key) && !v.trim().is_empty())
    {
        return Some(PathBuf::from(val.trim()));
    }
    if let Some(val) = outer_env(primary_env_key).filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(val));
    }
    if share_saves && uses_shared_dir {
        if let Some(shared) = shared_dir {
            return Some(shared.to_path_buf());
        }
    }
    if let Some(rt_dir) = runtime_specific_dir {
        return Some(rt_dir.to_path_buf());
    }
    fallback_local_subdir
        .and_then(|sub| local_app_data.map(|base| base.join(sub).join("data")))
}

/// Atomically writes `bytes` to `dst` using a sibling temp file + rename (falling back to direct
/// write if rename fails).
fn write_file_atomic(dst: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp_name = format!(
        ".{}.viper-tmp-{}",
        dst.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "settings".into()),
        std::process::id()
    );
    let tmp = dst.with_file_name(tmp_name);
    if std::fs::write(&tmp, bytes).is_ok() {
        if std::fs::rename(&tmp, dst).is_ok() {
            return Ok(());
        }
        let _ = std::fs::remove_file(&tmp);
    }
    std::fs::write(dst, bytes)
}

fn copy_file_atomic(src: &Path, dst: &Path) -> std::io::Result<()> {
    let bytes = std::fs::read(src)?;
    write_file_atomic(dst, &bytes)
}

fn profile_path(title_dir: &Path, runtime_key: &str) -> PathBuf {
    title_dir.join(format!("settings.{runtime_key}.ini"))
}

fn read_owner(title_dir: &Path) -> Option<String> {
    std::fs::read_to_string(title_dir.join(OWNER_MARKER))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// RAII guard that isolates `<data_dir>\7952987A\settings.ini` per runtime across a game launch.
pub struct SettingsGuard {
    title_dir: PathBuf,
    runtime_key: String,
    saved: bool,
}

impl SettingsGuard {
    /// Swaps `<data_dir>\7952987A\settings.ini` to `runtime_key`'s isolated profile before launch.
    pub fn enter(data_dir: &Path, runtime_key: String) -> Self {
        let title_dir = data_dir.join(TITLE_ID);
        if title_dir.is_dir() {
            let live = title_dir.join(LIVE_SETTINGS);
            let target = profile_path(&title_dir, &runtime_key);
            match read_owner(&title_dir) {
                None => {
                    // First launch with isolation enabled: back up pre-existing `settings.ini`
                    // once and adopt it for this runtime so nothing is unexpectedly reset.
                    if live.is_file() {
                        let backup = title_dir.join(PRE_ISOLATION_BACKUP);
                        if !backup.exists() {
                            let _ = copy_file_atomic(&live, &backup);
                        }
                        if !target.is_file() {
                            let _ = copy_file_atomic(&live, &target);
                        }
                    }
                    let _ = write_file_atomic(&title_dir.join(OWNER_MARKER), runtime_key.as_bytes());
                }
                Some(prev) if prev == runtime_key => {
                    // Same runtime as last launch: keep live `settings.ini` (honors manual edits),
                    // or restore from snapshot if the live file was deleted.
                    if !live.is_file() && target.is_file() {
                        let _ = copy_file_atomic(&target, &live);
                    }
                }
                Some(prev) => {
                    // Switching runtimes: snapshot the previous owner's live `settings.ini` first
                    // (crash recovery + external launcher edits), then load this runtime's profile.
                    if live.is_file() {
                        let prev_profile = profile_path(&title_dir, &prev);
                        if let Err(e) = copy_file_atomic(&live, &prev_profile) {
                            eprintln!(
                                "VIper: could not snapshot settings.ini for {prev}: {e}"
                            );
                        }
                    }
                    if target.is_file() {
                        match copy_file_atomic(&target, &live) {
                            Ok(()) => {
                                println!(
                                    "settings       switched settings.ini ({prev} -> {runtime_key})"
                                );
                            }
                            Err(e) => {
                                eprintln!(
                                    "VIper: could not restore settings.ini for {runtime_key}: {e}"
                                );
                            }
                        }
                    } else if live.is_file() {
                        match std::fs::remove_file(&live) {
                            Ok(()) => {
                                println!(
                                    "settings       isolated fresh settings.ini for {runtime_key} (saved {prev}'s)"
                                );
                            }
                            Err(e) => {
                                eprintln!(
                                    "VIper: could not clear previous settings.ini for {runtime_key}: {e}"
                                );
                            }
                        }
                    }
                    let _ = write_file_atomic(&title_dir.join(OWNER_MARKER), runtime_key.as_bytes());
                }
            }
        }
        Self {
            title_dir,
            runtime_key,
            saved: false,
        }
    }

    /// Snapshots the runtime's current `settings.ini` into `settings.<runtime_key>.ini`.
    pub fn save(&mut self) {
        if self.saved {
            return;
        }
        self.saved = true;
        let live = self.title_dir.join(LIVE_SETTINGS);
        if live.is_file() {
            let target = profile_path(&self.title_dir, &self.runtime_key);
            if let Err(e) = copy_file_atomic(&live, &target) {
                eprintln!(
                    "VIper: could not save isolated settings.ini for {}: {e}",
                    self.runtime_key
                );
            }
            let _ = write_file_atomic(
                &self.title_dir.join(OWNER_MARKER),
                self.runtime_key.as_bytes(),
            );
        }
    }
}

impl Drop for SettingsGuard {
    fn drop(&mut self) {
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn tmp(tag: &str) -> PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let id = N.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "viper-settings-iso-{tag}-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn runtime_keys_distinguish_portable_vodka_versions() {
        let root = tmp("keys");
        let v7 = root.join("vodka-BBC").join("vodka.exe");
        let v9 = root.join("vodka-9").join("vodka.exe");
        std::fs::create_dir_all(v7.parent().unwrap()).unwrap();
        std::fs::create_dir_all(v9.parent().unwrap()).unwrap();
        std::fs::write(&v7, b"").unwrap();
        std::fs::write(&v9, b"").unwrap();

        let k7 = runtime_key_for_exe(&v7);
        let k9 = runtime_key_for_exe(&v9);
        assert_ne!(k7, k9);
        assert!(k7.starts_with("vodka-bbc-"), "k7={k7}");
        assert!(k9.starts_with("vodka-9-"), "k9={k9}");
        assert_eq!(runtime_key_for_managed("larp-amd"), "larp-amd");

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn isolates_vodka9_and_vodka7_settings_while_keeping_saves_shared() {
        let root = tmp("vodka-iso");
        let data_dir = root.join("data");
        let title_dir = data_dir.join(TITLE_ID);
        let save_file = title_dir.join("saves").join("slot0").join("0");
        std::fs::create_dir_all(save_file.parent().unwrap()).unwrap();
        std::fs::write(&save_file, b"shared-story-save").unwrap();

        let k9 = "vodka-9-aaaaaaaa".to_string();
        let k7 = "vodka-bbc-bbbbbbbb".to_string();

        // 1. VODKA 9 runs and writes VODKA 9-only keys (FPV, language, exposure, nvapi_cvv).
        {
            let mut g9 = SettingsGuard::enter(&data_dir, k9.clone());
            std::fs::write(
                title_dir.join(LIVE_SETTINGS),
                b"language=en\nexposure=1.2\nnvapi_cvv=1\nfirst_person_view=1\n",
            )
            .unwrap();
            g9.save();
        }
        assert!(profile_path(&title_dir, &k9).is_file());

        // 2. VODKA 7 launches against the same shared data folder: must NOT see VODKA 9's keys.
        {
            let mut g7 = SettingsGuard::enter(&data_dir, k7.clone());
            assert!(
                !title_dir.join(LIVE_SETTINGS).exists(),
                "fresh VODKA 7 launch must not inherit VODKA 9 settings.ini"
            );
            // Shared saves must remain completely untouched.
            assert_eq!(std::fs::read(&save_file).unwrap(), b"shared-story-save");
            // VODKA 7 writes its own clean settings.
            std::fs::write(title_dir.join(LIVE_SETTINGS), b"upscaler=dlss\n").unwrap();
            g7.save();
        }
        assert_eq!(
            std::fs::read_to_string(profile_path(&title_dir, &k7)).unwrap(),
            "upscaler=dlss\n"
        );

        // 3. VODKA 9 launches again: its original settings.ini is restored.
        {
            let _g9 = SettingsGuard::enter(&data_dir, k9.clone());
            let live = std::fs::read_to_string(title_dir.join(LIVE_SETTINGS)).unwrap();
            assert!(live.contains("first_person_view=1"));
            assert!(live.contains("nvapi_cvv=1"));
            assert!(!live.contains("upscaler=dlss"));
        }

        // 4. VODKA 7 launches again: its own settings.ini is restored cleanly.
        {
            let _g7 = SettingsGuard::enter(&data_dir, k7.clone());
            let live = std::fs::read_to_string(title_dir.join(LIVE_SETTINGS)).unwrap();
            assert_eq!(live, "upscaler=dlss\n");
            assert_eq!(std::fs::read(&save_file).unwrap(), b"shared-story-save");
        }

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn preserves_external_launcher_edits_and_recovers_from_crash() {
        let root = tmp("external-edit");
        let data_dir = root.join("data");
        let title_dir = data_dir.join(TITLE_ID);
        std::fs::create_dir_all(&title_dir).unwrap();

        let k9 = "vodka-9-11111111".to_string();
        let k7 = "vodka-bbc-22222222".to_string();

        // Simulate VODKA 9 running and crashing before save() (forget the guard).
        let g9 = SettingsGuard::enter(&data_dir, k9.clone());
        std::fs::write(title_dir.join(LIVE_SETTINGS), b"first_person_view=0\n").unwrap();
        std::mem::forget(g9);

        // External VODKA 9 launcher toggles First Person View in settings.ini.
        std::fs::write(title_dir.join(LIVE_SETTINGS), b"first_person_view=1\n").unwrap();

        // VODKA 7 launches via VIper: snapshots VODKA 9's latest external edit, then isolates VODKA 7.
        {
            let _g7 = SettingsGuard::enter(&data_dir, k7.clone());
            assert!(!title_dir.join(LIVE_SETTINGS).exists());
            assert_eq!(
                std::fs::read_to_string(profile_path(&title_dir, &k9)).unwrap(),
                "first_person_view=1\n"
            );
        }

        // Switching back to VODKA 9 restores the external launcher edit.
        {
            let _g9 = SettingsGuard::enter(&data_dir, k9.clone());
            assert_eq!(
                std::fs::read_to_string(title_dir.join(LIVE_SETTINGS)).unwrap(),
                "first_person_view=1\n"
            );
        }

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn first_run_adopts_and_backs_up_existing_settings_ini() {
        let root = tmp("first-run");
        let data_dir = root.join("data");
        let title_dir = data_dir.join(TITLE_ID);
        std::fs::create_dir_all(&title_dir).unwrap();
        std::fs::write(title_dir.join(LIVE_SETTINGS), b"legacy=1\n").unwrap();

        let k1 = "larp".to_string();
        {
            let _g = SettingsGuard::enter(&data_dir, k1.clone());
            assert_eq!(
                std::fs::read_to_string(title_dir.join(LIVE_SETTINGS)).unwrap(),
                "legacy=1\n"
            );
            assert_eq!(
                std::fs::read_to_string(title_dir.join(PRE_ISOLATION_BACKUP)).unwrap(),
                "legacy=1\n"
            );
            assert_eq!(
                std::fs::read_to_string(profile_path(&title_dir, &k1)).unwrap(),
                "legacy=1\n"
            );
        }

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn same_runtime_keeps_manual_edits_and_restores_if_deleted() {
        let root = tmp("same-rt");
        let data_dir = root.join("data");
        let title_dir = data_dir.join(TITLE_ID);
        std::fs::create_dir_all(&title_dir).unwrap();

        let k = "darner".to_string();
        {
            let mut g = SettingsGuard::enter(&data_dir, k.clone());
            std::fs::write(title_dir.join(LIVE_SETTINGS), b"a=1\n").unwrap();
            g.save();
        }
        // User edits settings.ini manually in Notepad.
        std::fs::write(title_dir.join(LIVE_SETTINGS), b"a=2\n").unwrap();
        {
            let mut g = SettingsGuard::enter(&data_dir, k.clone());
            assert_eq!(
                std::fs::read_to_string(title_dir.join(LIVE_SETTINGS)).unwrap(),
                "a=2\n"
            );
            g.save();
        }
        // User accidentally deletes live settings.ini -> restored from snapshot.
        std::fs::remove_file(title_dir.join(LIVE_SETTINGS)).unwrap();
        {
            let _g = SettingsGuard::enter(&data_dir, k.clone());
            assert_eq!(
                std::fs::read_to_string(title_dir.join(LIVE_SETTINGS)).unwrap(),
                "a=2\n"
            );
        }

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn resolve_effective_data_dir_respects_priority() {
        let shared = PathBuf::from("/local/VIper/data");
        let rt_dir = PathBuf::from("/vodka/data");
        let local = PathBuf::from("/local");
        let no_env = |_: &str| None;

        // Custom env wins over everything.
        let custom = vec![("LARP_DATA_DIR".to_string(), "/custom/data".to_string())];
        assert_eq!(
            resolve_effective_data_dir(
                "LARP_DATA_DIR",
                &custom,
                &no_env,
                Some(&rt_dir),
                true,
                true,
                Some(&shared),
                Some("larp"),
                Some(&local),
            ),
            Some(PathBuf::from("/custom/data"))
        );

        // Outer env wins over shared and runtime-specific.
        let outer = |k: &str| (k == "LARP_DATA_DIR").then(|| OsString::from("/outer/data"));
        assert_eq!(
            resolve_effective_data_dir(
                "LARP_DATA_DIR",
                &[],
                &outer,
                Some(&rt_dir),
                true,
                true,
                Some(&shared),
                Some("larp"),
                Some(&local),
            ),
            Some(PathBuf::from("/outer/data"))
        );

        // Shared dir wins when share_saves && uses_shared_dir.
        assert_eq!(
            resolve_effective_data_dir(
                "LARP_DATA_DIR",
                &[],
                &no_env,
                Some(&rt_dir),
                true,
                true,
                Some(&shared),
                Some("larp"),
                Some(&local),
            ),
            Some(shared.clone())
        );

        // VODKA (uses_shared_dir = false) uses its own runtime_specific_dir even when share_saves = true.
        assert_eq!(
            resolve_effective_data_dir(
                "LARP_DATA_DIR",
                &[],
                &no_env,
                Some(&rt_dir),
                true,
                false,
                Some(&shared),
                Some("larp"),
                Some(&local),
            ),
            Some(rt_dir)
        );
    }
}
