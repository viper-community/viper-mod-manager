//! What this launcher carries built in: the K&M mod (seeded into the mods folder), the hot-reload
//! host and the K&M settings page.

/// The hot-reload host built into this launcher (`mods/hotload`, when it was built first): put
/// into the mods folder when the VIper folder has a `hotreload` folder.
#[cfg(viper_hot_loader)]
pub fn hot_loader() -> Option<&'static [u8]> {
    Some(include_bytes!(env!("VIPER_HOT_LOADER_PATH")))
}
#[cfg(not(viper_hot_loader))]
pub fn hot_loader() -> Option<&'static [u8]> {
    None
}

/// The built-in semantic Keyboard & Mouse mod (`viper_kbm.dll`), when built first.
#[cfg(viper_default_kbm)]
pub fn default_kbm_mod() -> Option<&'static [u8]> {
    Some(include_bytes!(env!("VIPER_DEFAULT_KBM_PATH")))
}
#[cfg(not(viper_default_kbm))]
pub fn default_kbm_mod() -> Option<&'static [u8]> {
    None
}

/// Version of the built-in K&M mod (`viper_kbm.dll`), when built first.
#[cfg(viper_default_kbm)]
pub fn default_kbm_version() -> Option<&'static str> {
    Some(env!("VIPER_DEFAULT_KBM_VERSION"))
}
#[cfg(not(viper_default_kbm))]
pub fn default_kbm_version() -> Option<&'static str> {
    None
}

/// Custom launcher settings UI for the built-in K&M mod (`viper_kbm.ui.html`).
#[cfg(viper_default_kbm_ui)]
pub fn default_kbm_ui() -> Option<&'static str> {
    Some(include_str!(env!("VIPER_DEFAULT_KBM_UI_PATH")))
}
#[cfg(not(viper_default_kbm_ui))]
pub fn default_kbm_ui() -> Option<&'static str> {
    None
}
