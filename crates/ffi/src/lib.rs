#![allow(clippy::missing_safety_doc)]

#[cfg(feature = "ts")]
pub mod ts;

use std::ffi::{c_char, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;

use serde::Serialize;
use tonight_core::engine::{Engine, Fault};
use tonight_core::wire::{Answer, Request, WireError};

#[derive(Serialize)]
struct Envelope {
    #[serde(skip_serializing_if = "Option::is_none")]
    ok: Option<Answer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<WireError>,
}

fn out_string(text: String) -> *mut c_char {
    CString::new(text).map_or(ptr::null_mut(), CString::into_raw)
}

unsafe fn borrowed<'a>(bytes: *const u8, len: usize) -> &'a [u8] {
    if bytes.is_null() || len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(bytes, len)
    }
}

pub fn answer(engine: &mut Engine, request: &[u8]) -> String {
    let result = serde_json::from_slice::<Request>(request)
        .map_err(|_| Fault::BadRequest)
        .and_then(|request| engine.handle(request));
    let envelope = match result {
        Ok(answer) => Envelope { ok: Some(answer), error: None },
        Err(fault) => Envelope { ok: None, error: Some(fault.wire()) },
    };
    serde_json::to_string(&envelope).unwrap_or_default()
}

#[no_mangle]
pub extern "C" fn tonight_alloc(len: usize) -> *mut u8 {
    let mut buffer: Vec<u8> = Vec::with_capacity(len.max(1));
    let at = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    at
}

#[no_mangle]
pub unsafe extern "C" fn tonight_free(bytes: *mut u8, len: usize) {
    if !bytes.is_null() {
        drop(Vec::from_raw_parts(bytes, 0, len.max(1)));
    }
}

#[no_mangle]
pub unsafe extern "C" fn tonight_open(doc: *const u8, len: usize) -> *mut Engine {
    let doc = borrowed(doc, len);
    catch_unwind(|| Engine::open(doc).map_or(ptr::null_mut(), |engine| Box::into_raw(Box::new(engine))))
        .unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn tonight_close(engine: *mut Engine) {
    if !engine.is_null() {
        drop(Box::from_raw(engine));
    }
}

#[no_mangle]
pub unsafe extern "C" fn tonight_call(engine: *mut Engine, request: *const u8, len: usize) -> *mut c_char {
    let Some(engine) = engine.as_mut() else {
        return ptr::null_mut();
    };
    let request = borrowed(request, len);
    catch_unwind(AssertUnwindSafe(|| out_string(answer(engine, request)))).unwrap_or(ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn tonight_string_free(text: *mut c_char) {
    if !text.is_null() {
        drop(CString::from_raw(text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;

    unsafe fn call(engine: *mut Engine, request: &str) -> serde_json::Value {
        let out = tonight_call(engine, request.as_ptr(), request.len());
        assert!(!out.is_null());
        let value = serde_json::from_str(CStr::from_ptr(out).to_str().expect("the answer is UTF-8")).expect("JSON");
        tonight_string_free(out);
        value
    }

    #[test]
    fn a_shelf_crosses_the_abi_and_back() {
        unsafe {
            let engine = tonight_open(ptr::null(), 0);
            assert!(!engine.is_null());
            let saved = call(
                engine,
                r#"{"op":"saveGame","id":"g1","fields":{"name":"Azul","minPlayers":2,"maxPlayers":4},"now":5}"#,
            );
            assert_eq!(saved["ok"]["id"], "g1");
            let shelf = call(engine, r#"{"op":"shelf","filter":{"players":3}}"#);
            assert_eq!(shelf["ok"]["rows"][0]["game"]["fields"]["name"], "Azul");
            assert_eq!(shelf["ok"]["rows"][0]["game"]["lastPlayed"], 0);
            let refused = call(engine, r#"{"op":"saveGame","id":"g2","fields":{"name":""},"now":5}"#);
            assert_eq!(refused["error"]["code"], "invalid");
            assert_eq!(refused["error"]["field"], "name");
            assert_eq!(call(engine, "nonsense")["error"]["code"], "badRequest");

            let doc = call(engine, r#"{"op":"export"}"#)["ok"]["doc"].as_str().expect("a document").to_string();
            tonight_close(engine);

            let buffer = tonight_alloc(doc.len());
            ptr::copy_nonoverlapping(doc.as_ptr(), buffer, doc.len());
            let reopened = tonight_open(buffer, doc.len());
            tonight_free(buffer, doc.len());
            assert_eq!(call(reopened, r#"{"op":"game","id":"g1"}"#)["ok"]["game"]["fields"]["name"], "Azul");
            tonight_close(reopened);

            assert!(tonight_open(b"{".as_ptr(), 1).is_null());
        }
    }
}
