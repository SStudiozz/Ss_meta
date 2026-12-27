//! SS_META / VTA native library 0.4.0

pub mod android;
pub mod graphics;
pub mod input;
pub mod meta;
// `openxr_bridge` modules are excluded until their source files are implemented.
pub mod openxr_abi;
pub mod runtime;
pub mod tracking;

#[cfg(target_os = "android")]
fn init_android_log() {
    use android_logger::Config;
    android_logger::init_once(
        Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("VTA"),
    );
}

#[cfg(not(target_os = "android"))]
fn init_android_log() {}

#[no_mangle]
pub extern "C" fn vta_on_load() {
    init_android_log();
    log::info!("VTA native library loaded (0.4.0)");
}
