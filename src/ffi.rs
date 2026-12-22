//! The C interface: `redreed_respell` and `redreed_free`.
use std::ffi::{CStr, CString, c_char};

/// `text` (UTF-8, zero-terminated) with each "read" respelled as it is said; free it with `redreed_free`.
/// NULL when `text` is NULL or not UTF-8.
///
/// # Safety
/// `text` is NULL or a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn redreed_respell(text: *const c_char) -> *mut c_char {
    if text.is_null() {
        return std::ptr::null_mut();
    }
    let Ok(s) = unsafe { CStr::from_ptr(text) }.to_str() else {
        return std::ptr::null_mut();
    };
    CString::new(crate::respell(s)).map_or(std::ptr::null_mut(), CString::into_raw)
}

/// Frees what `redreed_respell` returned.
///
/// # Safety
/// `text` is NULL or a string `redreed_respell` returned, not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn redreed_free(text: *mut c_char) {
    if !text.is_null() {
        drop(unsafe { CString::from_raw(text) });
    }
}
