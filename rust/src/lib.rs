//! SS_META native library – minimal JNI prototype.
//!
//! Provides only version and status strings. No graphics, Vulkan, OpenXR,
//! emulation, or compatibility engine code.

use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::jstring;

/// Build / version identification returned to Java.
const NATIVE_VERSION: &str = "ssmeta-native 0.1.0 (prototype)";

/// Short status string.
const NATIVE_STATUS: &str = "ready";

/// JNI entry: returns the native version string.
///
/// Java signature:
///   private static native String nativeGetVersion();
#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeGetVersion(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let output = env
        .new_string(NATIVE_VERSION)
        .expect("Failed to create Java string for native version");
    output.into_raw()
}

/// JNI entry: returns a short status string.
///
/// Java signature:
///   private static native String nativeGetStatus();
#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeGetStatus(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let output = env
        .new_string(NATIVE_STATUS)
        .expect("Failed to create Java string for native status");
    output.into_raw()
}

// Suppress unused import warnings in some toolchains; JString is kept for
// future expansion of the JNI surface.
#[allow(dead_code)]
fn _keep_jstring(_: JString) {}
