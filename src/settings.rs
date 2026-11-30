//! Persisted user preferences and the resolved interface language.
//!
//! Preferences live in the platform config directory so a language choice
//! survives restarts:
//!
//! - Windows: `%APPDATA%\Spread\settings.json`
//! - macOS: `~/Library/Application Support/Spread/settings.json`
//! - other: `$XDG_CONFIG_HOME/spread/settings.json`

use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};
use std::{cell::RefCell, fs, path::PathBuf, rc::Rc};

use crate::i18n::Lang;

/// On-disk representation. Kept separate from the resolved state so adding a
/// preference stays backwards compatible with existing files.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct StoredSettings {
    /// `None` means "follow the system locale".
    language: Option<Lang>,
    /// Whether opening a workbook shows the "preview only" banner.
    preview_notice: bool,
}

impl Default for StoredSettings {
    fn default() -> Self {
        Self {
            language: None,
            preview_notice: true,
        }
    }
}

struct Settings {
    stored: StoredSettings,
    language: Lang,
}

/// Shared handle used by every window so a language switch reaches all of them.
#[derive(Clone)]
pub struct SettingsHandle(Rc<RefCell<Settings>>);

thread_local! {
    /// The UI is single-threaded, so a thread-local keeps the handle reachable
    /// from every view without threading it through each constructor.
    static GLOBAL: std::cell::RefCell<Option<SettingsHandle>> = const {
        std::cell::RefCell::new(None)
    };
}

/// Installs the process-wide settings handle during startup.
pub fn init() -> SettingsHandle {
    GLOBAL.with(|slot| {
        slot.borrow_mut()
            .get_or_insert_with(SettingsHandle::load)
            .clone()
    })
}

/// The process-wide settings handle; [`init`] must have run first.
pub fn global() -> SettingsHandle {
    GLOBAL.with(|slot| {
        slot.borrow()
            .clone()
            .expect("settings::init() runs during application startup")
    })
}

impl SettingsHandle {
    /// Loads the settings file, falling back to defaults when it is missing or
    /// unreadable; a broken file must not stop the viewer from starting.
    pub fn load() -> Self {
        let stored = settings_path()
            .and_then(|path| fs::read_to_string(&path).ok())
            .and_then(|contents| serde_json::from_str::<StoredSettings>(&contents).ok())
            .unwrap_or_default();
        let language = stored.language.unwrap_or_else(Lang::detect);
        Self(Rc::new(RefCell::new(Settings { stored, language })))
    }

    /// The language currently in effect.
    pub fn language(&self) -> Lang {
        self.0.borrow().language
    }

    /// The stored preference; `None` follows the system locale.
    pub fn language_preference(&self) -> Option<Lang> {
        self.0.borrow().stored.language
    }

    pub fn strings(&self) -> &'static crate::i18n::Strings {
        self.language().strings()
    }

    /// Whether opening a workbook shows the "preview only" banner.
    pub fn preview_notice(&self) -> bool {
        self.0.borrow().stored.preview_notice
    }

    /// Applies and persists whether the preview banner is shown.
    pub fn set_preview_notice(&self, enabled: bool) -> Result<()> {
        self.0.borrow_mut().stored.preview_notice = enabled;
        self.save()
    }

    /// Applies and persists a language preference.
    pub fn set_language(&self, preference: Option<Lang>) -> Result<()> {
        {
            let mut settings = self.0.borrow_mut();
            settings.stored.language = preference;
            settings.language = preference.unwrap_or_else(Lang::detect);
        }
        self.save()
    }

    fn save(&self) -> Result<()> {
        let Some(path) = settings_path() else {
            return Ok(());
        };
        self.save_to(&path)
    }

    fn save_to(&self, path: &PathBuf) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
        }
        let stored = self.0.borrow().stored.clone();
        let json = serde_json::to_string_pretty(&stored)?;
        fs::write(path, json).with_context(|| format!("writing {}", path.display()))?;
        Ok(())
    }

    /// Builds a handle without touching the user's real settings file.
    #[cfg(test)]
    fn for_test(language: Option<Lang>, preview_notice: bool) -> Self {
        Self(Rc::new(RefCell::new(Settings {
            stored: StoredSettings {
                language,
                preview_notice,
            },
            language: language.unwrap_or(Lang::En),
        })))
    }
}

fn settings_path() -> Option<PathBuf> {
    platform_config_dir().map(|dir| dir.join("settings.json"))
}

fn platform_config_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("Spread"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME")
            .map(|home| PathBuf::from(home).join("Library/Application Support/Spread"))
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .map(|dir| dir.join("spread"))
    }
}

/// Parses a settings file at `path` without touching the user's real config.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_settings_are_backwards_compatible() {
        let settings: StoredSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings.language, None);
        assert!(settings.preview_notice, "older files keep the banner on");

        let settings: StoredSettings = serde_json::from_str(r#"{"language":"zh"}"#).unwrap();
        assert_eq!(settings.language, Some(Lang::Zh));

        let settings: StoredSettings =
            serde_json::from_str(r#"{"language":"en","unknown":1}"#).unwrap();
        assert_eq!(settings.language, Some(Lang::En));

        let settings: StoredSettings = serde_json::from_str(r#"{"preview_notice":false}"#).unwrap();
        assert!(!settings.preview_notice);
    }

    #[test]
    fn serializes_language_codes_and_notice_flag() {
        let json = serde_json::to_string(&StoredSettings {
            language: Some(Lang::Zh),
            preview_notice: false,
        })
        .unwrap();
        assert_eq!(json, r#"{"language":"zh","preview_notice":false}"#);
    }

    #[test]
    fn saves_a_file_that_loads_back() {
        let path = crate::test_support::scratch_path("settings.json");
        let handle = SettingsHandle::for_test(Some(Lang::Zh), false);

        handle.save_to(&path).unwrap();

        let stored: StoredSettings =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(stored.language, Some(Lang::Zh));
        assert!(!stored.preview_notice);

        fs::remove_file(path).unwrap();
    }

    #[test]
    fn config_dir_is_named_after_the_app() {
        let Some(dir) = platform_config_dir() else {
            return;
        };
        assert_eq!(
            dir.file_name().and_then(|name| name.to_str()),
            Some("Spread")
        );
    }
}
