# SS_META

**SS_META** is an experimental Android compatibility-layer research project with a Java host app and a Rust native component called VTA.

The project currently provides a local APK inventory, a local virtual-device profile, basic input-state code, phone-orientation input, and passive Bluetooth diagnostics. It is **not yet a Quest emulator** and cannot currently run Quest Store games.

## Current implementation

| Area | Status |
|---|---|
| Android app + ARM64/ARM32 native builds | Implemented |
| Local APK import, metadata display, and removal | Implemented; APKs are not installed or launched |
| Local Quest profile selection | Implemented; profile is not Meta registration or device spoofing |
| Passive Bluetooth LE diagnostics | Implemented; scan-only |
| Android Vulkan/GLES 3 and rotation-vector feature probes | Implemented; reports advertised hardware support only |
| Native Android graphics smoke test | Implemented; Vulkan surface/swapchain clear-and-present with EGL/GLES 3 fallback |
| Rust touch-stick and button state | Implemented as an internal input API |
| Phone rotation-vector → VTA orientation input | Implemented while the home screen is in the foreground |
| OpenXR-shaped instance/system ABI subset | Prototype; not a complete Android OpenXR runtime |
| OpenXR Vulkan/OpenGL ES extension negotiation and graphics requirements | Partial; discovery/requirements only, no session binding or XR frame compositor |
| Android OpenXR loader discovery and runtime packaging | Not implemented |
| Host-side Vulkan/EGL surface and swapchain presentation | Implemented in Graphics Test; not connected to OpenXR application swapchains |
| Quest APK execution or compatibility translation | Not implemented |
| Quest Store authentication, library retrieval, or downloads | Not implemented |

## Build

The Android project targets Android 5.0+ and packages ARM64 (`arm64-v8a`) and ARM32 (`armeabi-v7a`) native libraries.

The CI workflow builds a debug APK and runs native Rust tests:

```bash
cargo test --manifest-path rust/Cargo.toml
./gradlew assembleDebug
```

The GitHub Actions workflow also uploads the debug APK as an artifact.

## Safety and scope

- Imported APKs are copied into SS_META's private storage and inspected for package metadata only.
- SS_META does not install or launch imported packages.
- The Quest profiles are local compatibility descriptors. They do not alter Android Build properties, fabricate headset credentials, or register hardware with Meta.
- Bluetooth diagnostics only listen for nearby BLE advertisements. They do not pair, connect, advertise, or transmit headset identity.
- No Meta account credentials, entitlement data, or Store download endpoints are used.

See [docs/VTA.md](docs/VTA.md) for the native architecture and current limitations.

## License

GPL-3.0-or-later. See [License](License).
