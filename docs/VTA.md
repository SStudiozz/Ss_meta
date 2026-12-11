# VTA — VR To Android (SS_META native engine)

Version: **0.2.0** (initial implementation)

## Goal

Run **compatible** Meta Quest Android applications on ordinary Android phones using:

- **Flat touchscreen mode** (default): dual virtual sticks, action buttons, touch look
- **Motion-assisted mode**: rotation-vector sensor → virtual head orientation

No physical VR controllers or headset required.

## What 0.2 actually implements

| Area | Status |
|------|--------|
| Runtime instance/session/frame **state machine** | Implemented + unit tested |
| Capability reporting | Implemented |
| Dual-stick normalization + deadzone | Implemented + unit tested |
| Button state map | Implemented + unit tested |
| Motion quaternion + calibration | Implemented + unit tested |
| Control profile structure | Implemented |
| Meta extension **registry** (honest statuses) | Implemented + unit tested |
| Graphics backend **selection** | Implemented; **init returns failure (not faked)** |
| JNI surface for engine/input/motion | Implemented |
| System OpenXR runtime registration | **Not implemented** (see below) |
| Real Vulkan/GLES device/swapchain | **Not implemented** |
| Loading/running Quest APKs | **Not implemented** |
| OpenXR action → stick mapping live loop | Architecture ready |

## OpenXR on Android — critical constraint

The Android OpenXR **loader** discovers runtimes via system mechanisms (installed runtime packages / manifests), **not** by merely shipping an app-local `libssmeta_native.so`.

Therefore:

1. VTA **must not** claim to be a system OpenXR runtime in 0.2.
2. Quest titles that call `xrCreateInstance` through the platform loader will **not** automatically bind to this library.
3. A future path requires one of:
   - A separately installed **runtime broker package** registered with the loader
   - Loader configuration / privileged install (device-dependent, often requires root or OEM cooperation)
   - In-process interception of a **repackaged** client (legal/technical constraints; out of scope here)

VTA 0.2 implements a **local** runtime-like state machine and JNI API for SS_META’s own UI and future in-process integration experiments. It does **not** export a loader-discoverable OpenXR ICD.

## Modules

```
rust/src/
  runtime/     instance, session, frame, capabilities
  graphics/    backend selection (Vulkan / GLES)
  input/       sticks, buttons, motion, profiles
  meta/        extension registry
  android/     JNI + platform helpers
```

## Build

### Host unit tests

```bash
cd rust
cargo test
```

Verified locally: **10/10 tests passed** (instance, session, frame, sticks, buttons, motion, graphics selection honesty, extensions, profile, capabilities).

### Android native

```bash
export ANDROID_NDK_HOME=...
cd rust
cargo ndk -t arm64-v8a -t armeabi-v7a -o ../app/src/main/jniLibs build --release
```

Or use GitHub Actions workflow `Build APK`.

## JNI (Java `NativeBridge`)

- `nativeGetVersion` / `nativeGetStatus`
- `nativeEngineInit` / `nativeEngineShutdown`
- `nativeBeginSession` / `nativeEndSession`
- `nativeCapabilities` / `nativeExtensionReport`
- `nativeSelectGraphics`
- `nativeSetStick` / `nativeReleaseStick` / `nativeGetStickX|Y`
- `nativeSetButton`
- `nativeUpdateMotion` / `nativeRecalibrateMotion` / `nativeGetHeadYaw|Pitch`
- `nativeSetMotionEnabled` / `nativeInitLog`

## Target hardware

- Primary: Redmi 13C, Android 15, Mali-G52 MC2
- ABI: arm64-v8a, armeabi-v7a
- minSdk: 26

## License

GPL-3.0-or-later (SS_META). Dependencies: jni (MIT/Apache-2.0), glam (MIT/Apache-2.0), once_cell, parking_lot, log, android_logger — all GPL-compatible.
