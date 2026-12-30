//! Built-in multi-mailbox presets (18 providers) for Himalia v0.0.1.

use crate::json_escape;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TlsMode { ImplicitTls, StartTls, PlainLocal }

impl TlsMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ImplicitTls => "implicit_tls",
            Self::StartTls => "starttls",
            Self::PlainLocal => "plain_local",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthMethod { OAuth2Xoauth2, AppPasswordOrAuthCode, Password }

impl AuthMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OAuth2Xoauth2 => "oauth2_xoauth2",
            Self::AppPasswordOrAuthCode => "app_password_or_auth_code",
            Self::Password => "password",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MailboxPreset {
    pub id: &'static str,
    pub display_name: &'static str,
    pub domain_hints: &'static [&'static str],
    pub imap_host: &'static str,
    pub imap_port: u16,
    pub imap_tls: TlsMode,
    pub smtp_host: &'static str,
    pub smtp_port: u16,
    pub smtp_tls: TlsMode,
    pub auth_method: AuthMethod,
    pub requires_imap_id: bool,
    pub folder_notes: &'static str,
    pub accent_hue: u16,
}

impl MailboxPreset {
    pub fn to_json(&self) -> String {
        let hints = self.domain_hints.iter().map(|h| format!(r#""{}""#, json_escape(h))).collect::<Vec<_>>().join(",");
        format!(
            r#"{{"id":"{}","display_name":"{}","domain_hints":[{}],"imap_host":"{}","imap_port":{},"imap_tls":"{}","smtp_host":"{}","smtp_port":{},"smtp_tls":"{}","auth_method":"{}","requires_imap_id":{},"folder_notes":"{}","accent_hue":{}}}"#,
            json_escape(self.id), json_escape(self.display_name), hints,
            json_escape(self.imap_host), self.imap_port, self.imap_tls.as_str(),
            json_escape(self.smtp_host), self.smtp_port, self.smtp_tls.as_str(),
            self.auth_method.as_str(), self.requires_imap_id, json_escape(self.folder_notes), self.accent_hue
        )
    }
}

pub const PRESETS: [MailboxPreset; 18] = [
    MailboxPreset { id: "outlook", display_name: "Outlook / Microsoft 365", domain_hints: &["outlook.com", "hotmail.com", "live.com", "msn.com", "office365.com"], imap_host: "outlook.office365.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.office365.com", smtp_port: 587, smtp_tls: TlsMode::StartTls, auth_method: AuthMethod::OAuth2Xoauth2, requires_imap_id: false, folder_notes: "RFC 6154 SPECIAL-USE; Modified UTF-7.", accent_hue: 235 },
    MailboxPreset { id: "gmail", display_name: "Gmail", domain_hints: &["gmail.com", "googlemail.com"], imap_host: "imap.gmail.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.gmail.com", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::OAuth2Xoauth2, requires_imap_id: false, folder_notes: "[Gmail] Modified UTF-7 labels.", accent_hue: 24 },
    MailboxPreset { id: "163", display_name: "163 Mail", domain_hints: &["163.com"], imap_host: "imap.163.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.163.com", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::AppPasswordOrAuthCode, requires_imap_id: true, folder_notes: "RFC 2971 IMAP ID required; GB18030 fallback.", accent_hue: 158 },
    MailboxPreset { id: "126", display_name: "126 Mail", domain_hints: &["126.com"], imap_host: "imap.126.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.126.com", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::AppPasswordOrAuthCode, requires_imap_id: true, folder_notes: "RFC 2971 IMAP ID required; GB18030 fallback.", accent_hue: 196 },
    MailboxPreset { id: "qq", display_name: "QQ Mail", domain_hints: &["qq.com", "vip.qq.com"], imap_host: "imap.qq.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.qq.com", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::AppPasswordOrAuthCode, requires_imap_id: false, folder_notes: "Modified UTF-7 folders; QQ auth code.", accent_hue: 48 },
    MailboxPreset { id: "yeah", display_name: "yeah.net", domain_hints: &["yeah.net"], imap_host: "imap.yeah.net", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.yeah.net", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::AppPasswordOrAuthCode, requires_imap_id: true, folder_notes: "RFC 2971 IMAP ID required.", accent_hue: 142 },
    MailboxPreset { id: "foxmail", display_name: "Foxmail", domain_hints: &["foxmail.com"], imap_host: "imap.qq.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.qq.com", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::AppPasswordOrAuthCode, requires_imap_id: false, folder_notes: "Shares Tencent QQ Mail backend.", accent_hue: 210 },
    MailboxPreset { id: "icloud", display_name: "iCloud Mail", domain_hints: &["icloud.com", "me.com", "mac.com"], imap_host: "imap.mail.me.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.mail.me.com", smtp_port: 587, smtp_tls: TlsMode::StartTls, auth_method: AuthMethod::AppPasswordOrAuthCode, requires_imap_id: false, folder_notes: "Apple App-Specific Password.", accent_hue: 216 },
    MailboxPreset { id: "yahoo", display_name: "Yahoo Mail", domain_hints: &["yahoo.com", "ymail.com", "rocketmail.com"], imap_host: "imap.mail.yahoo.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.mail.yahoo.com", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::AppPasswordOrAuthCode, requires_imap_id: false, folder_notes: "App Password recommended.", accent_hue: 292 },
    MailboxPreset { id: "fastmail", display_name: "Fastmail", domain_hints: &["fastmail.com", "fastmail.fm"], imap_host: "imap.fastmail.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.fastmail.com", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::AppPasswordOrAuthCode, requires_imap_id: false, folder_notes: "RFC 6154 & UTF-8=ACCEPT.", accent_hue: 224 },
    MailboxPreset { id: "proton_bridge", display_name: "Proton Mail Bridge", domain_hints: &["proton.me", "protonmail.com", "pm.me"], imap_host: "127.0.0.1", imap_port: 1143, imap_tls: TlsMode::StartTls, smtp_host: "127.0.0.1", smtp_port: 1025, smtp_tls: TlsMode::StartTls, auth_method: AuthMethod::Password, requires_imap_id: false, folder_notes: "Local Proton Mail Bridge daemon.", accent_hue: 274 },
    MailboxPreset { id: "zoho", display_name: "Zoho Mail", domain_hints: &["zoho.com", "zohomail.com"], imap_host: "imap.zoho.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.zoho.com", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::AppPasswordOrAuthCode, requires_imap_id: false, folder_notes: "Regional endpoints supported.", accent_hue: 204 },
    MailboxPreset { id: "gmx", display_name: "GMX Mail", domain_hints: &["gmx.com", "gmx.net", "gmx.de"], imap_host: "imap.gmx.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "mail.gmx.com", smtp_port: 587, smtp_tls: TlsMode::StartTls, auth_method: AuthMethod::AppPasswordOrAuthCode, requires_imap_id: false, folder_notes: "App Password; STARTTLS 587.", accent_hue: 230 },
    MailboxPreset { id: "aol", display_name: "AOL Mail", domain_hints: &["aol.com", "aim.com"], imap_host: "imap.aol.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.aol.com", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::AppPasswordOrAuthCode, requires_imap_id: false, folder_notes: "App Password required with 2FA.", accent_hue: 256 },
    MailboxPreset { id: "yandex", display_name: "Yandex Mail", domain_hints: &["yandex.com", "yandex.ru", "ya.ru"], imap_host: "imap.yandex.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.yandex.com", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::OAuth2Xoauth2, requires_imap_id: false, folder_notes: "XOAUTH2 or App Password.", accent_hue: 32 },
    MailboxPreset { id: "aliyun", display_name: "Aliyun Mail", domain_hints: &["aliyun.com", "alibaba-inc.com"], imap_host: "imap.aliyun.com", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.aliyun.com", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::AppPasswordOrAuthCode, requires_imap_id: false, folder_notes: "Enterprise domains use imap.qiye.aliyun.com.", accent_hue: 30 },
    MailboxPreset { id: "feishu", display_name: "Lark / Feishu Mail", domain_hints: &["feishu.cn", "larksuite.com"], imap_host: "imap.feishu.cn", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "smtp.feishu.cn", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::AppPasswordOrAuthCode, requires_imap_id: false, folder_notes: "International Lark uses imap.larksuite.com.", accent_hue: 190 },
    MailboxPreset { id: "custom", display_name: "Custom IMAP / SMTP", domain_hints: &[], imap_host: "", imap_port: 993, imap_tls: TlsMode::ImplicitTls, smtp_host: "", smtp_port: 465, smtp_tls: TlsMode::ImplicitTls, auth_method: AuthMethod::Password, requires_imap_id: false, folder_notes: "User-configured IMAP/SMTP.", accent_hue: 238 },
];

pub const fn preset_count() -> usize { PRESETS.len() }
pub fn find_preset(id: &str) -> Option<&'static MailboxPreset> { PRESETS.iter().find(|p| p.id.eq_ignore_ascii_case(id)) }
pub fn presets_to_json() -> String {
    let mut out = String::from("[");
    for (i, p) in PRESETS.iter().enumerate() { if i > 0 { out.push(','); } out.push_str(&p.to_json()); }
    out.push(']');
    out
}
