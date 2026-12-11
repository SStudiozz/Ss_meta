//! Android / JNI integration helpers.

pub mod platform;

#[cfg(target_os = "android")]
pub mod jni_api;

pub use platform::PlatformInfo;
