//! Himalia v0.0.1 portable Rust core.

pub mod charset;
pub mod db;
pub mod ffi;
pub mod presets;
pub mod settings;

pub use charset::{decode_modified_utf7, decode_text_safe, encode_modified_utf7, CharsetError};
pub use db::{schema_sql, SCHEMA_VERSION};
pub use presets::{
    find_preset, preset_count, presets_to_json, AuthMethod, MailboxPreset, TlsMode, PRESETS,
};
pub use settings::{AppSettings, SettingsError};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn version() -> &'static str {
    VERSION
}

pub fn smoke_summary_json() -> String {
    format!(
        r#"{{"version":"{}","presets":{},"schema_version":{},"zero_external_crates":true}}"#,
        json_escape(VERSION),
        preset_count(),
        SCHEMA_VERSION
    )
}

pub(crate) fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_matches_v001() {
        assert_eq!(version(), "0.0.1");
        let summary = smoke_summary_json();
        assert!(summary.contains(r#""version":"0.0.1""#));
        assert!(summary.contains(r#""presets":18"#));
    }

    #[test]
    fn test_all_18_presets_valid_and_unique() {
        assert_eq!(PRESETS.len(), 18);
        for id in [
            "outlook", "gmail", "163", "126", "qq", "yeah", "foxmail",
            "icloud", "yahoo", "fastmail", "proton_bridge", "zoho",
            "gmx", "aol", "yandex", "aliyun", "feishu", "custom",
        ] {
            assert!(find_preset(id).is_some(), "missing preset id: {id}");
        }
        assert!(find_preset("163").unwrap().requires_imap_id);
        assert!(find_preset("126").unwrap().requires_imap_id);
        assert!(find_preset("yeah").unwrap().requires_imap_id);
    }

    #[test]
    fn test_modified_utf7_decoding_and_roundtrip() {
        for (encoded, expected) in [
            ("&XfJT0ZAB-", "已发送"),
            ("&g0l6P3ux-", "草稿箱"),
            ("&XfJSIJZk-", "已删除"),
            ("&V4NXPpCuTvY-", "垃圾邮件"),
            ("Test &- More", "Test & More"),
            ("INBOX/&XfJT0ZAB-", "INBOX/已发送"),
            ("INBOX", "INBOX"),
        ] {
            let decoded = decode_modified_utf7(encoded).expect("valid modified UTF-7");
            assert_eq!(decoded, expected);
            assert_eq!(encode_modified_utf7(expected), encoded);
        }
        assert!(decode_modified_utf7("&unterminated").is_err());
    }

    #[test]
    fn test_settings_roundtrip_and_validation() {
        let defaults = AppSettings::default();
        defaults.validate().expect("default settings must be valid");
        let parsed = AppSettings::from_json(&defaults.to_json()).expect("parse defaults");
        assert_eq!(parsed, defaults);
    }

    #[test]
    fn test_schema_contains_required_tables() {
        let sql = schema_sql();
        for token in [
            "PRAGMA journal_mode = WAL;",
            "CREATE TABLE IF NOT EXISTS accounts",
            "CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts",
            "himalia-cid://",
        ] {
            assert!(sql.contains(token));
        }
    }
}
