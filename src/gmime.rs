#[allow(
    non_upper_case_globals,
    non_camel_case_types,
    non_snake_case,
    dead_code
)]
#[allow(unsafe_op_in_unsafe_fn, clippy::all)]
mod ffi {
    include!(concat!(env!("OUT_DIR"), "/gmime.rs"));
}

use std::ffi::{CStr, c_void};
use std::sync::Once;

static INIT: Once = Once::new();

/// Parses the given eMail and tells whether the given header is present.
/// Returns None if the eMail is malformed.
pub(crate) fn has_header(mail: &[u8], name: &CStr) -> Option<bool> {
    INIT.call_once(|| unsafe { ffi::g_mime_init() });

    unsafe {
        let stream = ffi::g_mime_stream_mem_new_with_buffer(mail.as_ptr() as *const _, mail.len());
        let parser = ffi::g_mime_parser_new_with_stream(stream);

        let message = ffi::g_mime_parser_construct_message(parser, std::ptr::null_mut());

        let result = if message.is_null() {
            None
        } else {
            let found = !ffi::g_mime_object_get_header(message as *mut _, name.as_ptr()).is_null();
            ffi::g_object_unref(message as *mut c_void);
            Some(found)
        };

        ffi::g_object_unref(parser as *mut c_void);
        ffi::g_object_unref(stream as *mut c_void);

        result
    }
}
