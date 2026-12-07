#![allow(unsafe_op_in_unsafe_fn)]

//! C ABI for [`asic-rs`](asic_rs).
//!
//! Complex values cross the FFI boundary as UTF-8 JSON strings. Opaque
//! pointers ([`AsicFactory`], [`AsicMiner`]) hide Rust ownership. All async
//! work is driven by an internal multi-thread Tokio runtime so callers see
//! synchronous C functions.
//!
//! # Memory
//! - Strings returned by this library must be freed with [`asic_rs_free_string`].
//! - Factory and miner handles must be freed with their respective free functions.
//! - On error, most functions return null / false / -1 and set a thread-local
//!   error message retrievable via [`asic_rs_last_error`].

mod error;
mod factory;
mod miner;
mod runtime;

pub use factory::AsicFactory;
pub use miner::AsicMiner;

use std::os::raw::c_char;

use asic_rs::{FirmwareCacheConfig, configure_firmware_cache};

/// Library (FFI crate) version as a static C string. Do not free.
#[unsafe(no_mangle)]
pub extern "C" fn asic_rs_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

/// Configure automatic firmware downloads before the first cached download.
/// A null directory uses memory. A zero size disables retention.
/// Returns 0 on success or -1 with `asic_rs_last_error()` on failure.
///
/// # Safety
/// The directory must be null or point to a valid null-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asic_rs_configure_firmware_cache(
    directory: *const c_char,
    max_bytes: u64,
) -> i32 {
    error::ffi_guard(-1, || {
        let directory = if directory.is_null() {
            None
        } else {
            match error::cstr_to_str(directory) {
                Ok(path) => Some(path.into()),
                Err(message) => {
                    error::set_error(message);
                    return -1;
                }
            }
        };
        match configure_firmware_cache(FirmwareCacheConfig {
            directory,
            max_bytes,
        }) {
            Ok(()) => 0,
            Err(err) => {
                error::set_error_from(err);
                -1
            }
        }
    })
}

pub use error::{asic_rs_free_string, asic_rs_last_error};
pub use factory::asic_rs_free_miner_list;

#[cfg(test)]
mod test;
