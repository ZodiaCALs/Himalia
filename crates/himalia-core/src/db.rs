//! SQLite WAL + FTS5 local cache schema for Himalia v0.0.1.

pub const SCHEMA_VERSION: u32 = 1;

pub const SCHEMA_SQL: &str = r#"
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
PRAGMA synchronous = NORMAL;

CREATE TABLE IF NOT EXISTS accounts (
    id TEXT PRIMARY KEY, preset_id TEXT NOT NULL, display_name TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE, imap_host TEXT NOT NULL, imap_port INTEGER NOT NULL,
    smtp_host TEXT NOT NULL, smtp_port INTEGER NOT NULL, accent_hue INTEGER NOT NULL DEFAULT 238,
    requires_imap_id INTEGER NOT NULL DEFAULT 0, created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS folders (
    id TEXT PRIMARY KEY, account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    raw_name TEXT NOT NULL, display_name TEXT NOT NULL, special_use TEXT,
    unread_count INTEGER NOT NULL DEFAULT 0, total_count INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS messages (
    id TEXT PRIMARY KEY, account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    folder_id TEXT NOT NULL REFERENCES folders(id) ON DELETE CASCADE, uid INTEGER, message_id TEXT,
    sender_name TEXT NOT NULL, sender_email TEXT NOT NULL, subject TEXT NOT NULL, snippet TEXT NOT NULL,
    body_html TEXT, body_text TEXT, received_at INTEGER NOT NULL,
    is_unread INTEGER NOT NULL DEFAULT 1, is_starred INTEGER NOT NULL DEFAULT 0, has_remote_img INTEGER NOT NULL DEFAULT 0
);

CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts USING fts5(message_id UNINDEXED, sender_name, sender_email, subject, body_text);

-- Inline cid: resources mapped to himalia-cid://<attachment_id>
CREATE TABLE IF NOT EXISTS attachments (
    id TEXT PRIMARY KEY, message_id TEXT NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    content_id TEXT, cid_url TEXT, filename TEXT NOT NULL, mime_type TEXT NOT NULL, size_bytes INTEGER NOT NULL DEFAULT 0, local_path TEXT
);

CREATE TABLE IF NOT EXISTS drafts (
    id TEXT PRIMARY KEY, account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    to_addrs TEXT NOT NULL, cc_addrs TEXT NOT NULL DEFAULT '', subject TEXT NOT NULL DEFAULT '',
    body_html TEXT NOT NULL DEFAULT '', body_text TEXT NOT NULL DEFAULT '', scheduled_send_at INTEGER, updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS app_settings (key TEXT PRIMARY KEY, value_json TEXT NOT NULL, updated_at INTEGER NOT NULL);
"#;

pub fn schema_sql() -> &'static str { SCHEMA_SQL }
