//! TagTiger's settings and license check, on top of GlowingCatRustKit.
//!
//! The kit keeps the shared part of the settings file (license, use counter,
//! theme, font size) and the license-key scheme; [`Prefs`] holds TagTiger's
//! own settings. Both are stored together in
//! `~/.config/glowingcat/tagtiger-settings.json`.
//!
//! The use counter (successful tag writes) is now stored as `use_count`; the
//! kit still reads the old `tag_count` name, so existing counts carry over.

use glowingcat_rust_kit as kit;
use serde::{Deserialize, Serialize};

use crate::license::LICENSE_SALT;

/// The settings file: the kit's shared fields plus [`Prefs`].
pub type Settings = kit::Settings<Prefs>;

/// Unlicensed users see the donation splash every this many tag writes.
pub const NAG_EVERY: u64 = 5;

/// The expected 16-character license key for an email address.
#[cfg(test)]
pub fn expected_key(email: &str) -> String {
    kit::license::expected_key(LICENSE_SALT, email)
}

/// Show a key as `XXXX-XXXX-XXXX-XXXX`.
pub fn format_key(raw: &str) -> String {
    kit::license::format_key(raw)
}

/// A key without dashes or spaces, uppercased.
pub fn normalize_key(key: &str) -> String {
    kit::license::normalize_key(key)
}

/// Whether `key` is a valid TagTiger license for `email`.
pub fn is_valid(key: &str, email: &str) -> bool {
    kit::license::is_valid(LICENSE_SALT, key, email)
}

/// TagTiger's own settings, stored next to the kit's in the same file.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prefs {
    /// TMDB v4 read access token (Bearer). When set, it takes precedence over
    /// the `TMDB_BEARER_TOKEN` / `TMDB_API_KEY` environment variables.
    #[serde(default)]
    pub tmdb_bearer_token: String,
    /// The Highlight color per theme; blank follows the OS selection color.
    /// Not written while both themes follow the OS.
    #[serde(
        default,
        skip_serializing_if = "kit::highlight::UserHighlight::is_unset"
    )]
    pub highlight: kit::highlight::UserHighlight,
}

impl kit::AppSettings for Prefs {
    const SLUG: &'static str = "tagtiger";
    const LICENSE_SALT: &'static str = LICENSE_SALT;

    fn sanitize(&mut self) {
        self.highlight = std::mem::take(&mut self.highlight).sanitized();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_existing_settings_file_keeps_its_count_and_token() {
        // Written by TagTiger 1.3.0, before the kit.
        let old = r#"{
            "license_key": "", "license_email": "", "tag_count": 9,
            "tmdb_bearer_token": "tok", "theme": "Dark", "font_size": "System"
        }"#;
        let s = Settings::from_json(old);
        assert_eq!(s.use_count, 9);
        assert_eq!(s.tmdb_bearer_token, "tok");
        let saved: serde_json::Value = serde_json::from_str(&s.to_json().unwrap()).unwrap();
        assert_eq!(saved["use_count"], 9);
        assert_eq!(saved["tmdb_bearer_token"], "tok");
        assert!(saved.get("tag_count").is_none());
        assert!(
            saved.get("highlight").is_none(),
            "unset highlight is not written"
        );
    }

    #[test]
    fn the_splash_is_due_every_fifth_write_for_unlicensed_users() {
        let mut s = Settings::default();
        let due: Vec<bool> = (0..10).map(|_| s.register_use(NAG_EVERY)).collect();
        assert_eq!(due.iter().filter(|d| **d).count(), 2);
        assert!(due[4] && due[9]);
        let email = "user@example.com";
        let mut licensed = Settings {
            license_email: email.into(),
            license_key: format_key(&expected_key(email)),
            ..Settings::default()
        };
        assert!(is_valid(&normalize_key(&licensed.license_key), email));
        assert!((0..10).all(|_| !licensed.register_use(NAG_EVERY)));
    }

    #[test]
    fn settings_are_kept_in_the_glowingcat_config_folder() {
        let home = std::env::temp_dir().join(format!("tagtiger-kit-{}", std::process::id()));
        kit::paths::set_home_for_thread(Some(home.clone()));
        assert_eq!(
            Settings::path(),
            home.join(".config/glowingcat/tagtiger-settings.json")
        );
        kit::paths::set_home_for_thread(None);
        let _ = std::fs::remove_dir_all(&home);
    }
}
