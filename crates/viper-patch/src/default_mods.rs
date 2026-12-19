//! Store mods every player gets once by default. The launcher installs each id in
//! [`DEFAULT_STORE_MODS`] through the ordinary store install the first time it sees a VIper folder
//! without it, and records the id in `mods/.viper-default-mods` (one id per line). A recorded id is
//! never offered again, so a mod the player removes or switches off afterwards stays that way. A
//! player who already has the mod only gets it recorded.

use std::path::{Path, PathBuf};

/// Store ids installed once per VIper folder by default.
pub const DEFAULT_STORE_MODS: &[&str] = &["kerosene"];

/// The record of default mods already installed (or found installed), in the mods folder.
const RECORD_FILE: &str = ".viper-default-mods";

fn record_path(home: &Path) -> PathBuf {
    crate::mods::dir(home).join(RECORD_FILE)
}

fn load(home: &Path) -> Vec<String> {
    std::fs::read_to_string(record_path(home))
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

fn save(home: &Path, ids: &[String]) -> Result<(), String> {
    let d = crate::mods::dir(home);
    std::fs::create_dir_all(&d).map_err(|e| crate::fetch::format_io_error("cannot create", &d, &e))?;
    let mut text = ids.join("\n");
    text.push('\n');
    crate::fetch::write_atomic(&record_path(home), text.as_bytes())
}

/// Whether store mod `id` is installed in `home`, by any of the records an install leaves: the
/// VISE store state, the signed store's `.store.toml`, or the launcher's `.viper-marketplace.json`.
/// A switched-off mod is still installed.
pub fn is_installed(home: &Path, id: &str) -> bool {
    if crate::vise::StoreState::load(home).installed.contains_key(id) {
        return true;
    }
    if crate::store::State::load(home).is_ok_and(|s| s.installed.contains_key(id)) {
        return true;
    }
    std::fs::read_to_string(crate::mods::dir(home).join(".viper-marketplace.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .is_some_and(|v| v.get("installed").and_then(|i| i.get(id)).is_some())
}

/// Whether files of default mod `id` are already in a VISE folder the player put there by hand:
/// VIper's own VISE folder, or an external VISE (e.g. one inside a VODKA folder) whose plugins or
/// scripts folder holds an entry named after the mod. Installing a second copy would make VISE
/// load it twice.
pub fn is_present_unmanaged(home: &Path, id: &str, external_dirs: &[PathBuf]) -> bool {
    let named = |name: &str| name.to_ascii_lowercase().starts_with(&id.to_ascii_lowercase());
    if crate::vise::scan_mods(home).iter().any(|m| !m.bundled && named(&m.file)) {
        return true;
    }
    external_dirs.iter().any(|d| {
        std::fs::read_dir(d)
            .map(|rd| rd.flatten().any(|e| named(&e.file_name().to_string_lossy())))
            .unwrap_or(false)
    })
}

/// Records that default mod `id` was installed in `home`, so it is never installed by default again.
pub fn record(home: &Path, id: &str) -> Result<(), String> {
    let mut ids = load(home);
    if ids.iter().any(|i| i == id) {
        return Ok(());
    }
    ids.push(id.to_string());
    save(home, &ids)
}

/// The default store mods still to install in `home`. One already installed (by the player or an
/// earlier launcher) is recorded here and not returned.
pub fn pending(home: &Path) -> Vec<&'static str> {
    pending_among(home, DEFAULT_STORE_MODS)
}

fn pending_among<'a>(home: &Path, ids: &[&'a str]) -> Vec<&'a str> {
    let mut done = load(home);
    let mut due = Vec::new();
    let mut found = false;
    for &id in ids {
        if done.iter().any(|d| d == id) {
            continue;
        }
        if is_installed(home, id) {
            done.push(id.to_string());
            found = true;
        } else {
            due.push(id);
        }
    }
    if found {
        let _ = save(home, &done);
    }
    due
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("viper-default-mods-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn install_vise(home: &Path, id: &str) {
        let mut st = crate::vise::StoreState::default();
        st.installed.insert(
            id.into(),
            crate::vise::InstalledViseMod {
                id: id.into(),
                file: "Kerosene.zip".into(),
                version: "1.0.0".into(),
                sha256: String::new(),
                kind: crate::vise::ModKind::Zip,
                enabled: true,
                files: vec!["plugins/Kerosene.asi".into()],
            },
        );
        st.save(home).unwrap();
    }

    #[test]
    fn a_hand_installed_copy_counts() {
        let h = tmp("unmanaged");
        let ext = h.join("vodka").join("plugins");
        std::fs::create_dir_all(&ext).unwrap();
        assert!(!is_present_unmanaged(&h, "kerosene", &[ext.clone()]));
        std::fs::write(ext.join("Kerosene.asi"), b"MZ").unwrap();
        assert!(is_present_unmanaged(&h, "kerosene", &[ext]));
    }

    #[test]
    fn kerosene_is_the_default() {
        assert_eq!(DEFAULT_STORE_MODS, &["kerosene"]);
    }

    #[test]
    fn fresh_home_is_due() {
        let d = tmp("fresh");
        assert_eq!(pending_among(&d, &["kerosene"]), vec!["kerosene"]);
        assert!(!record_path(&d).exists(), "nothing recorded until it is installed");
        assert_eq!(pending(&d), DEFAULT_STORE_MODS.to_vec());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn recorded_is_not_due() {
        let d = tmp("recorded");
        record(&d, "kerosene").unwrap();
        record(&d, "kerosene").unwrap();
        assert_eq!(load(&d), vec!["kerosene".to_string()]);
        assert!(pending_among(&d, &["kerosene", "other"]) == vec!["other"]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn removed_after_install_is_not_due() {
        let d = tmp("removed");
        install_vise(&d, "kerosene");
        record(&d, "kerosene").unwrap();
        // The player removes it: the VISE store state forgets it, the record stays.
        crate::vise::StoreState::default().save(&d).unwrap();
        assert!(!is_installed(&d, "kerosene"));
        assert!(pending_among(&d, &["kerosene"]).is_empty());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn already_installed_is_recorded_not_due() {
        // VISE store install.
        let d = tmp("have-vise");
        install_vise(&d, "kerosene");
        assert!(pending_among(&d, &["kerosene"]).is_empty());
        assert_eq!(load(&d), vec!["kerosene".to_string()]);
        std::fs::remove_dir_all(&d).unwrap();

        // Launcher marketplace record (switched off counts too: the record stays).
        let d = tmp("have-marketplace");
        std::fs::create_dir_all(crate::mods::dir(&d)).unwrap();
        std::fs::write(
            crate::mods::dir(&d).join(".viper-marketplace.json"),
            r#"{"installed":{"kerosene":{"file":"Kerosene.dll","name":"Kerosene","version":"1.0.0","sha256":""}}}"#,
        )
        .unwrap();
        assert!(pending_among(&d, &["kerosene"]).is_empty());
        assert_eq!(load(&d), vec!["kerosene".to_string()]);
        std::fs::remove_dir_all(&d).unwrap();

        // Signed store record.
        let d = tmp("have-store");
        crate::store::record_installed(&d, "kerosene", "Kerosene.dll", "1.0.0", "").unwrap();
        assert!(pending_among(&d, &["kerosene"]).is_empty());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
