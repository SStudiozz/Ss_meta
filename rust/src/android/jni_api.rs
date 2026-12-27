//! JNI exports for VTA. Package: com.sstudiozz.ssmeta.NativeBridge
//! Compiled only on target_os = android.

use crate::graphics::{select_backend, try_init};
use crate::input::{with_input, ButtonId, StickId};
use crate::meta::{DeviceProfile, ExtensionRegistry};
use crate::runtime::{with_engine, InstanceCreateInfo};
use jni::objects::{JClass, JObject, JString};
use std::ffi::c_void;
use jni::sys::{jboolean, jfloat, jint, jstring};
use jni::JNIEnv;

fn jstr(env: &mut JNIEnv, s: &str) -> jstring {
    env.new_string(s).expect("Java string alloc failed").into_raw()
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeGetVersion(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    jstr(&mut env, &format!("ssmeta-native {} (VTA)", env!("CARGO_PKG_VERSION")))
}


#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeGetDeviceIdentity(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    let summary = with_engine(|e| e.device_identity.summary());
    jstr(&mut env, &summary)
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeGetSystemProperties(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    let properties = with_engine(|e| e.system_properties().to_text());
    jstr(&mut env, &properties)
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeGetRuntimeSystemProperties(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    let result = with_engine(|engine| {
        match engine.active_system_id() {
            Ok(system_id) => engine.get_system_properties(system_id)
                .map(|properties| format!(
                    "system_id={}\n{}\norientation_tracking_supported={}\nposition_tracking_supported={}",
                    properties.system_id.0,
                    properties.device.to_text(),
                    properties.orientation_tracking_supported,
                    properties.position_tracking_supported
                ))
                .unwrap_or_else(|error| format!("system_query_error={}", error)),
            Err(error) => format!("system_query_error={}", error),
        }
    });
    jstr(&mut env, &result)
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeSetDeviceProfile(
    mut env: JNIEnv, _class: JClass, profile_id: JString,
) -> jstring {
    let id: String = match env.get_string(&profile_id) {
        Ok(value) => value.into(),
        Err(_) => return jstr(&mut env, "identity_error=invalid_profile_string"),
    };
    let result = match DeviceProfile::from_id(&id) {
        Some(profile) => with_engine(|e| {
            e.set_device_profile(profile);
            e.device_identity.summary()
        }),
        None => format!("identity_error=unknown_profile id={}", id),
    };
    jstr(&mut env, &result)
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeGetStatus(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    let status = with_engine(|e| e.status_summary());
    jstr(&mut env, &status)
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeEngineInit(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    let msg = with_engine(|e| {
        if e.instance.is_none() {
            match e.create_instance(InstanceCreateInfo::default()) {
                Ok(()) => e.status_summary(),
                Err(err) => format!("init_error: {}", err),
            }
        } else {
            e.status_summary()
        }
    });
    log::info!("VTA nativeEngineInit: {}", msg);
    jstr(&mut env, &msg)
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeEngineShutdown(
    _env: JNIEnv, _class: JClass,
) {
    with_engine(|e| {
        e.end_session();
        e.destroy_instance();
    });
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeBeginSession(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    let msg = with_engine(|e| match e.begin_session() {
        Ok(()) => e.status_summary(),
        Err(err) => format!("session_error: {}", err),
    });
    jstr(&mut env, &msg)
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeEndSession(
    _env: JNIEnv, _class: JClass,
) {
    with_engine(|e| e.end_session());
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeCapabilities(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    let s = with_engine(|e| e.capabilities.summary());
    jstr(&mut env, &s)
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeSetDetectedCapabilities(
    _env: JNIEnv,
    _class: JClass,
    vulkan_available: jboolean,
    gles_available: jboolean,
    motion_sensor_available: jboolean,
) {
    let summary = with_engine(|engine| {
        engine.set_detected_capabilities(
            vulkan_available != 0,
            gles_available != 0,
            motion_sensor_available != 0,
        );
        engine.capabilities.summary()
    });
    log::info!("VTA device capabilities: {}", summary);
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeExtensionReport(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    jstr(&mut env, &ExtensionRegistry::builtin().report())
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeSelectGraphics(
    mut env: JNIEnv, _class: JClass, prefer_vulkan: jboolean,
) -> jstring {
    let prefer = prefer_vulkan != 0;
    let (vulkan_available, gles_available) = with_engine(|engine| (
        engine.capabilities.supports_vulkan,
        engine.capabilities.supports_gles,
    ));
    let kind = select_backend(prefer, vulkan_available, gles_available);
    let msg = match kind {
        Some(k) => {
            let result = try_init(k);
            format!(
                "selected={:?} init_success={} msg={}",
                result.backend, result.success, result.message
            )
        }
        None => "selected=none init_success=false msg=no backend".into(),
    };
    jstr(&mut env, &msg)
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeSetStick(
    _env: JNIEnv, _class: JClass, stick: jint, dx: jfloat, dy: jfloat, radius: jfloat,
) {
    let id = if stick == 0 { StickId::Left } else { StickId::Right };
    with_input(|inp| inp.set_stick_from_touch(id, dx, dy, radius));
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeReleaseStick(
    _env: JNIEnv, _class: JClass, stick: jint,
) {
    let id = if stick == 0 { StickId::Left } else { StickId::Right };
    with_input(|inp| inp.release_stick(id));
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeSetButton(
    _env: JNIEnv, _class: JClass, button: jint, pressed: jboolean,
) {
    let id = match button {
        0 => ButtonId::A,
        1 => ButtonId::B,
        2 => ButtonId::X,
        3 => ButtonId::Y,
        4 => ButtonId::Menu,
        5 => ButtonId::System,
        6 => ButtonId::TriggerLeft,
        7 => ButtonId::TriggerRight,
        8 => ButtonId::GripLeft,
        9 => ButtonId::GripRight,
        n => ButtonId::Custom(n as u8),
    };
    with_input(|inp| inp.set_button(id, pressed != 0));
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeGetStickX(
    _env: JNIEnv, _class: JClass, stick: jint,
) -> jfloat {
    with_input(|inp| if stick == 0 { inp.left.x } else { inp.right.x })
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeGetStickY(
    _env: JNIEnv, _class: JClass, stick: jint,
) -> jfloat {
    with_input(|inp| if stick == 0 { inp.left.y } else { inp.right.y })
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeUpdateMotion(
    _env: JNIEnv, _class: JClass, rx: jfloat, ry: jfloat, rz: jfloat, rw: jfloat, timestamp_ns: jni::sys::jlong,
) {
    use crate::input::MotionSample;
    with_input(|inp| {
        inp.profile.motion_enabled = true;
        inp.update_motion(MotionSample { rx, ry, rz, rw, timestamp_ns });
    });
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeRecalibrateMotion(
    _env: JNIEnv, _class: JClass,
) {
    with_input(|inp| inp.recalibrate());
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeGetHeadYaw(
    _env: JNIEnv, _class: JClass,
) -> jfloat {
    with_input(|inp| inp.head.yaw)
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeGetHeadPitch(
    _env: JNIEnv, _class: JClass,
) -> jfloat {
    with_input(|inp| inp.head.pitch)
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeApplyTouchHeadSwipe(
    _env: JNIEnv, _class: JClass, dx_pixels: jfloat, dy_pixels: jfloat, degrees_per_pixel: jfloat,
) {
    crate::tracking::with_touch_head_pose(|pose| {
        pose.apply_swipe(dx_pixels, dy_pixels, degrees_per_pixel);
    });
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeResetTouchHeadPose(
    _env: JNIEnv, _class: JClass,
) {
    crate::tracking::with_touch_head_pose(|pose| pose.recenter());
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeGetTouchHeadYaw(
    _env: JNIEnv, _class: JClass,
) -> jfloat {
    crate::tracking::with_touch_head_pose(|pose| pose.yaw_degrees)
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeGetTouchHeadPitch(
    _env: JNIEnv, _class: JClass,
) -> jfloat {
    crate::tracking::with_touch_head_pose(|pose| pose.pitch_degrees)
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeSetMotionEnabled(
    _env: JNIEnv, _class: JClass, enabled: jboolean,
) {
    with_input(|inp| {
        inp.profile.motion_enabled = enabled != 0;
        if enabled == 0 {
            inp.recalibrate();
        }
    });
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeInitLog(
    mut env: JNIEnv, _class: JClass,
) -> jstring {
    let lines = crate::runtime::take_init_log();
    jstr(&mut env, &lines.join("\n"))
}


#[link(name = "android")]
extern "C" {
    fn ANativeWindow_fromSurface(
        env: *mut jni::sys::JNIEnv,
        surface: jni::sys::jobject,
    ) -> *mut c_void;
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeAttachGraphicsSurface(
    mut env: JNIEnv,
    _class: JClass,
    surface: JObject,
    prefer_vulkan: jboolean,
) -> jstring {
    let window = unsafe { ANativeWindow_fromSurface(env.get_raw(), surface.into_raw()) };
    if window.is_null() {
        return jstr(&mut env, "surface_error: ANativeWindow_fromSurface returned null");
    }
    match crate::graphics::android_host::attach(window, prefer_vulkan != 0) {
        Ok(status) => jstr(&mut env, &status),
        Err(error) => jstr(&mut env, &format!("graphics_error: {error}")),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeDrawGraphicsFrame(
    _env: JNIEnv,
    _class: JClass,
) -> jboolean {
    match crate::graphics::android_host::draw() {
        Ok(()) => 1,
        Err(error) => {
            log::error!("graphics frame failed: {error}");
            0
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_sstudiozz_ssmeta_NativeBridge_nativeDetachGraphicsSurface(
    _env: JNIEnv,
    _class: JClass,
) {
    crate::graphics::android_host::detach();
}

#[allow(dead_code)]
fn _unused_jstring(_: JString) {}
