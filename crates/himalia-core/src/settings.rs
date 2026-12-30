//! Complete AppSettings with zero-crate JSON serialization and validation.

use std::fmt;
use crate::json_escape;

#[derive(Debug, Clone, PartialEq)]
pub struct SettingsError { pub message: String }
impl fmt::Display for SettingsError { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "SettingsError: {}", self.message) } }
impl std::error::Error for SettingsError {}

#[derive(Debug, Clone, PartialEq)]
pub struct AppSettings {
    pub appearance: String,
    pub background_style: String,
    pub texture_intensity: f64,
    pub accent_mode: String,
    pub accent_hue: u16,
    pub glass_enabled: bool,
    pub glass_style: String,
    pub corner_style: String,
    pub density: String,
    pub font_family: String,
    pub text_scale: f64,
    pub nav_layout: String,
    pub pane_layout: String,
    pub reading_pane: String,
    pub opening_animation: bool,
    pub animation_speed: String,
    pub reduce_motion: bool,
    pub undo_send_secs: u32,
    pub remote_images: String,
    pub reader_theme: String,
    pub notifications_enabled: bool,
    pub sound_enabled: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            appearance: "light".into(), background_style: "paper".into(), texture_intensity: 0.35,
            accent_mode: "adaptive".into(), accent_hue: 238, glass_enabled: true, glass_style: "standard".into(),
            corner_style: "balanced".into(), density: "comfortable".into(), font_family: "system".into(),
            text_scale: 1.0, nav_layout: "sidebar".into(), pane_layout: "three_pane".into(),
            reading_pane: "right".into(), opening_animation: true, animation_speed: "normal".into(),
            reduce_motion: false, undo_send_secs: 10, remote_images: "ask".into(),
            reader_theme: "scoped_light".into(), notifications_enabled: true, sound_enabled: true,
        }
    }
}

impl AppSettings {
    pub fn validate(&self) -> Result<(), SettingsError> {
        let check = |f: &str, v: &str, a: &[&str]| if a.contains(&v) { Ok(()) } else { Err(SettingsError { message: format!("invalid {f}: '{v}'") }) };
        check("appearance", &self.appearance, &["light", "dark", "system"])?;
        check("background_style", &self.background_style, &["paper", "pure", "linen", "mist", "mica", "aurora"])?;
        check("accent_mode", &self.accent_mode, &["adaptive", "fixed"])?;
        check("glass_style", &self.glass_style, &["standard", "clear", "frosted", "smoked", "milky", "solid"])?;
        check("corner_style", &self.corner_style, &["sharp", "balanced", "rounded"])?;
        check("density", &self.density, &["compact", "comfortable", "spacious"])?;
        check("font_family", &self.font_family, &["system", "rounded", "serif", "mono"])?;
        check("nav_layout", &self.nav_layout, &["sidebar", "top_bar", "icon_rail"])?;
        check("pane_layout", &self.pane_layout, &["two_pane", "three_pane"])?;
        check("reading_pane", &self.reading_pane, &["right", "bottom", "hidden"])?;
        check("animation_speed", &self.animation_speed, &["calm", "normal", "snappy"])?;
        check("remote_images", &self.remote_images, &["block", "ask", "allow"])?;
        check("reader_theme", &self.reader_theme, &["scoped_light", "follow_app"])?;
        if !(0.0..=1.0).contains(&self.texture_intensity) { return Err(SettingsError { message: "texture_intensity out of range".into() }); }
        if self.accent_hue > 360 { return Err(SettingsError { message: "accent_hue out of range".into() }); }
        if !(0.85..=1.25).contains(&self.text_scale) { return Err(SettingsError { message: "text_scale out of range".into() }); }
        if self.undo_send_secs > 60 { return Err(SettingsError { message: "undo_send_secs out of range".into() }); }
        Ok(())
    }

    pub fn to_json(&self) -> String {
        format!(
            concat!(
                "{{",
                r#""appearance":"{}","background_style":"{}","texture_intensity":{:.2},"accent_mode":"{}","accent_hue":{},"#,
                r#""glass_enabled":{},"glass_style":"{}","corner_style":"{}","density":"{}","font_family":"{}","text_scale":{:.2},"#,
                r#""nav_layout":"{}","pane_layout":"{}","reading_pane":"{}","opening_animation":{},"animation_speed":"{}","#,
                r#""reduce_motion":{},"undo_send_secs":{},"remote_images":"{}","reader_theme":"{}","notifications_enabled":{},"sound_enabled":{}"#,
                "}}"
            ),
            json_escape(&self.appearance), json_escape(&self.background_style), self.texture_intensity, json_escape(&self.accent_mode), self.accent_hue,
            self.glass_enabled, json_escape(&self.glass_style), json_escape(&self.corner_style), json_escape(&self.density), json_escape(&self.font_family), self.text_scale,
            json_escape(&self.nav_layout), json_escape(&self.pane_layout), json_escape(&self.reading_pane), self.opening_animation, json_escape(&self.animation_speed),
            self.reduce_motion, self.undo_send_secs, json_escape(&self.remote_images), json_escape(&self.reader_theme), self.notifications_enabled, self.sound_enabled,
        )
    }

    pub fn from_json(json: &str) -> Result<Self, SettingsError> {
        let mut s = Self::default();
        let trimmed = json.trim();
        if !trimmed.starts_with('{') || !trimmed.ends_with('}') { return Err(SettingsError { message: "expected JSON object".into() }); }
        for pair in trimmed[1..trimmed.len() - 1].split(',') {
            let pair = pair.trim();
            if pair.is_empty() { continue; }
            let (k, v) = pair.split_once(':').ok_or_else(|| SettingsError { message: format!("malformed pair: {pair}") })?;
            let key = k.trim().trim_matches('"');
            let val = v.trim();
            let uq = || val.trim_matches('"').to_string();
            match key {
                "appearance" => s.appearance = uq(),
                "background_style" => s.background_style = uq(),
                "texture_intensity" => s.texture_intensity = val.parse().map_err(|_| SettingsError { message: "bad float".into() })?,
                "accent_mode" => s.accent_mode = uq(),
                "accent_hue" => s.accent_hue = val.parse().map_err(|_| SettingsError { message: "bad u16".into() })?,
                "glass_enabled" => s.glass_enabled = val == "true",
                "glass_style" => s.glass_style = uq(),
                "corner_style" => s.corner_style = uq(),
                "density" => s.density = uq(),
                "font_family" => s.font_family = uq(),
                "text_scale" => s.text_scale = val.parse().map_err(|_| SettingsError { message: "bad float".into() })?,
                "nav_layout" => s.nav_layout = uq(),
                "pane_layout" => s.pane_layout = uq(),
                "reading_pane" => s.reading_pane = uq(),
                "opening_animation" => s.opening_animation = val == "true",
                "animation_speed" => s.animation_speed = uq(),
                "reduce_motion" => s.reduce_motion = val == "true",
                "undo_send_secs" => s.undo_send_secs = val.parse().map_err(|_| SettingsError { message: "bad u32".into() })?,
                "remote_images" => s.remote_images = uq(),
                "reader_theme" => s.reader_theme = uq(),
                "notifications_enabled" => s.notifications_enabled = val == "true",
                "sound_enabled" => s.sound_enabled = val == "true",
                _ => {}
            }
        }
        s.validate()?;
        Ok(s)
    }
}
