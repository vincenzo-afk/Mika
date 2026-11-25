//! UniFFI bridge for Mika's cognitive core.

/// Returns the FFI contract version. Must match `BuildConfig.FFI_VERSION` in Kotlin.
pub fn ffi_version() -> u32 {
    1
}
