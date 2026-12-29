use crate::sources::{post, Event};
use serde_json::Value;
use std::ffi::CStr;
use std::os::raw::c_char;

type Item = (u32, String, String, String);

unsafe extern "C" {
    fn skylight_calendar_fetch(year: i32, month: i32, callback: extern "C" fn(i32, i32, bool, *const c_char));
}

pub fn fetch(year: i32, month: usize) {
    unsafe { skylight_calendar_fetch(year, month as i32 + 1, receive) }
}

extern "C" fn receive(year: i32, month: i32, allowed: bool, json: *const c_char) {
    if json.is_null() {
        post(Event::Calendar(year, month, false, vec![]));
        return;
    }
    let text = unsafe { CStr::from_ptr(json) }.to_string_lossy();
    let events = serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| Some((
            v["day"].as_u64()? as u32,
            v["time"].as_str()?.to_owned(),
            v["end_time"].as_str().unwrap_or("").to_owned(),
            v["title"].as_str()?.to_owned(),
        )))
        .collect::<Vec<Item>>();
    post(Event::Calendar(year, month, allowed, events));
}
