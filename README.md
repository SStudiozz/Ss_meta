# SS_META

Android host application and **VTA (VR To Android)** native engine — foundation for running compatible Meta Quest Android applications on ordinary phones.

**License:** GPL-3.0-or-later

## Status (honest)

| Area | Status |
|------|--------|
| Android UI, logging, settings | Implemented |
| VTA runtime state machine (instance/session/frame) | Implemented + unit tested |
| Dual-stick + button input model | Implemented + unit tested |
| Motion orientation + calibration | Implemented + unit tested |
| Meta extension registry | Implemented (most Unsupported) |
| Graphics backend **selection** | Implemented; GPU init **not** implemented (no fake success) |
| System OpenXR runtime for Android loader | **Not** implemented — see [docs/VTA.md](docs/VTA.md) |
| Quest APK loading / full compatibility | **Not** implemented |

## Control modes (design)

- **Flat touchscreen** (default): two virtual sticks, action buttons, touch look
- **Motion-assisted**: rotation-vector sensor → virtual head orientation

No headset or physical VR controllers required.

## Targets

- minSdk 26, ARM64 + ARM32 (no x86)
- Primary device intent: Redmi 13C / Mali-G52 class

## Build

### Rust unit tests

```bash
cd rust && cargo test
```

### Native + APK

Use GitHub Actions **Build APK**, or:

```bash
export ANDROID_NDK_HOME=...
cd rust && cargo ndk -t arm64-v8a -t armeabi-v7a -o ../app/src/main/jniLibs build --release
./gradlew assembleDebug
```

## Documentation

- [docs/VTA.md](docs/VTA.md) — architecture, OpenXR loader constraints, JNI surface
