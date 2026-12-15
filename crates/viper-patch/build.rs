// Embeds the VIper Framework artifacts (viper_asi.dll, viper_core.dll, xinput1_4.dll,
// version.dll, viper_hotload.dll, viper_trainer.dll, viper_kbm.dll, plus default config/UI HTML)
// when present.
//
// Resolution order for each artifact:
//   1. Explicit env var (VIPER_ASI_STUB, VIPER_ASI_CORE, VIPER_ASI_PROXY, VIPER_ASI_VERSION_PROXY,
//      VIPER_DEFAULT_MOD, VIPER_HOT_LOADER, VIPER_KBM_MOD, VIPER_DEFAULT_CONFIG, ...).
//   2. VIPER_FRAMEWORK_DIR (e.g. populated in CI from the pinned viper-community/viper release).
//   3. Local sibling checkout ../viper-framework/dist (and ../viper-framework/mods/examples/...).
use std::path::{Path, PathBuf};

fn read_package_version(cargo_toml: &Path) -> Option<String> {
    let text = std::fs::read_to_string(cargo_toml).ok()?;
    let mut in_package = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_package = trimmed == "[package]";
            continue;
        }
        if in_package {
            if let Some(rest) = trimmed.strip_prefix("version") {
                let rest = rest.trim_start();
                if let Some(rest) = rest.strip_prefix('=') {
                    let v = rest.trim().trim_matches('"').trim_matches('\'');
                    if !v.is_empty() {
                        return Some(v.to_string());
                    }
                }
            }
        }
    }
    None
}

fn find_first(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter().find(|p| p.exists()).cloned()
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let fw_dir = std::env::var("VIPER_FRAMEWORK_DIR").ok().filter(|v| !v.trim().is_empty()).map(PathBuf::from);
    let sibling_fw = manifest.join("../../../viper-framework");
    let sibling_dist = sibling_fw.join("dist");

    println!("cargo::rerun-if-env-changed=VIPER_FRAMEWORK_DIR");

    let resolve = |env_name: &str, dist_name: &str, sibling_rel: &str| -> PathBuf {
        println!("cargo::rerun-if-env-changed={env_name}");
        if let Ok(v) = std::env::var(env_name) {
            if !v.trim().is_empty() {
                let p = PathBuf::from(v);
                println!("cargo::rerun-if-changed={}", p.display());
                return p;
            }
        }
        let mut cands = Vec::new();
        if let Some(d) = &fw_dir {
            cands.push(d.join(dist_name));
        }
        cands.push(sibling_dist.join(dist_name));
        cands.push(sibling_fw.join(sibling_rel));
        let chosen = find_first(&cands).unwrap_or_else(|| cands.into_iter().next().unwrap());
        println!("cargo::rerun-if-changed={}", chosen.display());
        chosen
    };

    // Default trainer mod
    let trainer_path = resolve(
        "VIPER_DEFAULT_MOD",
        "viper_trainer.dll",
        "mods/examples/trainer/target/x86_64-pc-windows-msvc/release/viper_trainer.dll",
    );
    let trainer_toml = sibling_fw.join("mods/examples/trainer/Cargo.toml");
    println!("cargo::rerun-if-env-changed=VIPER_DEFAULT_MOD_VERSION");
    println!("cargo::rerun-if-changed={}", trainer_toml.display());
    println!("cargo::rustc-check-cfg=cfg(viper_default_mod)");
    if trainer_path.exists() {
        println!("cargo::rustc-cfg=viper_default_mod");
        println!("cargo::rustc-env=VIPER_DEFAULT_MOD_PATH={}", trainer_path.canonicalize().unwrap().display());
        let ver = std::env::var("VIPER_DEFAULT_MOD_VERSION")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .or_else(|| read_package_version(&trainer_toml))
            .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
        println!("cargo::rustc-env=VIPER_DEFAULT_MOD_VERSION={ver}");
    }

    // Hot-reload host
    let hot = resolve(
        "VIPER_HOT_LOADER",
        "viper_hotload.dll",
        "mods/hotload/target/x86_64-pc-windows-msvc/release/viper_hotload.dll",
    );
    println!("cargo::rustc-check-cfg=cfg(viper_hot_loader)");
    if hot.exists() {
        println!("cargo::rustc-cfg=viper_hot_loader");
        println!("cargo::rustc-env=VIPER_HOT_LOADER_PATH={}", hot.canonicalize().unwrap().display());
    }

    // Runtime loader DLLs (viper_asi.dll, viper_core.dll, xinput1_4.dll, version.dll)
    for (env_name, dist_name, rel, cfg) in [
        ("VIPER_ASI_STUB", "viper_asi.dll", "loader/asi/target/x86_64-pc-windows-msvc/release/viper_asi.dll", "viper_asi_stub"),
        ("VIPER_ASI_CORE", "viper_core.dll", "loader/core/target/x86_64-pc-windows-msvc/release/viper_core.dll", "viper_asi_core"),
        ("VIPER_ASI_PROXY", "xinput1_4.dll", "loader/proxy/target/x86_64-pc-windows-msvc/release/xinput1_4.dll", "viper_asi_proxy"),
        ("VIPER_ASI_VERSION_PROXY", "version.dll", "loader/version/target/x86_64-pc-windows-msvc/release/version.dll", "viper_asi_version_proxy"),
    ] {
        let p = resolve(env_name, dist_name, rel);
        println!("cargo::rustc-check-cfg=cfg({cfg})");
        if p.exists() {
            println!("cargo::rustc-cfg={cfg}");
            println!("cargo::rustc-env={env_name}_PATH={}", p.canonicalize().unwrap().display());
        }
    }

    // Default viper.toml config
    let config = resolve("VIPER_DEFAULT_CONFIG", "viper.toml", "mods/examples/trainer/viper.toml");
    println!("cargo::rustc-check-cfg=cfg(viper_default_config)");
    if config.exists() {
        println!("cargo::rustc-cfg=viper_default_config");
        println!("cargo::rustc-env=VIPER_DEFAULT_CONFIG_PATH={}", config.canonicalize().unwrap().display());
    }

    // Default trainer UI HTML
    let trainer_ui = resolve("VIPER_DEFAULT_TRAINER_UI", "viper_trainer.ui.html", "mods/examples/trainer/viper_trainer.ui.html");
    println!("cargo::rustc-check-cfg=cfg(viper_default_trainer_ui)");
    if trainer_ui.exists() {
        println!("cargo::rustc-cfg=viper_default_trainer_ui");
        println!("cargo::rustc-env=VIPER_DEFAULT_TRAINER_UI_PATH={}", trainer_ui.canonicalize().unwrap().display());
    }

    // Built-in semantic K&M mod + settings UI
    let kbm = resolve(
        "VIPER_KBM_MOD",
        "viper_kbm.dll",
        "mods/examples/kbm/target/x86_64-pc-windows-msvc/release/viper_kbm.dll",
    );
    let kbm_toml = sibling_fw.join("mods/examples/kbm/Cargo.toml");
    println!("cargo::rerun-if-env-changed=VIPER_DEFAULT_KBM_VERSION");
    println!("cargo::rerun-if-changed={}", kbm_toml.display());
    println!("cargo::rustc-check-cfg=cfg(viper_default_kbm)");
    if kbm.exists() {
        println!("cargo::rustc-cfg=viper_default_kbm");
        println!("cargo::rustc-env=VIPER_DEFAULT_KBM_PATH={}", kbm.canonicalize().unwrap().display());
        let ver = std::env::var("VIPER_DEFAULT_KBM_VERSION")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .or_else(|| read_package_version(&kbm_toml))
            .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
        println!("cargo::rustc-env=VIPER_DEFAULT_KBM_VERSION={ver}");
    }

    let kbm_ui = resolve("VIPER_DEFAULT_KBM_UI", "viper_kbm.ui.html", "mods/examples/kbm/viper_kbm.ui.html");
    println!("cargo::rustc-check-cfg=cfg(viper_default_kbm_ui)");
    if kbm_ui.exists() {
        println!("cargo::rustc-cfg=viper_default_kbm_ui");
        println!("cargo::rustc-env=VIPER_DEFAULT_KBM_UI_PATH={}", kbm_ui.canonicalize().unwrap().display());
    }
}
