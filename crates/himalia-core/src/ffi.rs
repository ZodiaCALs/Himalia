//! C ABI exports for Himalia v0.0.1.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use crate::{presets_to_json, smoke_summary_json, AppSettings, VERSION};

fn into_c_string(s: String) -> *mut c_char {
    CString::new(s).unwrap_or_else(|_| CString::new("{}").unwrap()).into_raw()
}

#[no_mangle]
pub extern "C" fn himalia_version() -> *mut c_char { into_c_string(VERSION.to_string()) }

#[no_mangle]
pub extern "C" fn himalia_presets_json() -> *mut c_char { into_c_string(presets_to_json()) }

#[no_mangle]
pub extern "C" fn himalia_default_settings_json() -> *mut c_char { into_c_string(AppSettings::default().to_json()) }

#[no_mangle]
pub unsafe extern "C" fn himalia_validate_settings_json(input_json: *const c_char) -> *mut c_char {
    if input_json.is_null() { return into_c_string(r#"{"error":"null input"}"#.into()); }
    let raw = match CStr::from_ptr(input_json).to_str() {
        Ok(s) => s,
        Err(_) => return into_c_string(r#"{"error":"invalid utf-8"}"#.into()),
    };
    match AppSettings::from_json(raw) {
        Ok(settings) => into_c_string(settings.to_json()),
        Err(err) => into_c_string(format!(r#"{{"error":"{}"}}"#, crate::json_escape(&err.message))),
    }
}

#[no_mangle]
pub extern "C" fn himalia_smoke_summary_json() -> *mut c_char { into_c_string(smoke_summary_json()) }

#[no_mangle]
pub unsafe extern "C" fn himalia_free_string(ptr: *mut c_char) {
    if !ptr.is_null() { drop(CString::from_raw(ptr)); }
}
