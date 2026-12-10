# SS_META

**Prototype foundation** — Android application structure, professional UI, navigation, logging, settings, and Java ↔ Rust JNI integration.

> Compatible application / VR / Quest support is **not** implemented in this phase.  
> This repository deliberately contains only the foundation described below.

## Current status

| Area                        | Status                          |
|-----------------------------|----------------------------------|
| Android project structure   | Complete                        |
| Professional dark UI        | Complete                        |
| Main / Diagnostics / Settings screens | Complete               |
| Centralized file logging    | Complete                        |
| Persistent settings         | Complete                        |
| Java ↔ Rust JNI bridge      | Complete (version + status)     |
| VR / Quest compatibility    | **Not started**                 |

## Requirements

- Android Studio Hedgehog (2023.1.1) or newer, or command-line Android SDK
- JDK 17
- Android SDK with API 34 and NDK (r25 or newer recommended)
- Rust toolchain with Android targets:
  ```bash
  rustup target add aarch64-linux-android armv7-linux-androideabi
  cargo install cargo-ndk
  ```

Minimum device: Android 8.0 (API 26).  
ABIs: `arm64-v8a`, `armeabi-v7a` only.

## Project layout

```
Ss_meta/
├── app/                          # Android application module
│   ├── build.gradle
│   ├── src/main/
│   │   ├── AndroidManifest.xml
│   │   ├── java/com/sstudiozz/ssmeta/
│   │   │   ├── MainActivity.java
│   │   │   ├── DiagnosticsActivity.java
│   │   │   ├── SettingsActivity.java
│   │   │   ├── NativeBridge.java
│   │   │   ├── Logger.java
│   │   │   ├── LogEntry.java
│   │   │   ├── SettingsManager.java
│   │   │   └── SsMetaApplication.java
│   │   ├── jniLibs/              # Place built .so files here
│   │   └── res/
├── rust/                         # Native library
│   ├── Cargo.toml
│   └── src/lib.rs
├── build.gradle
├── settings.gradle
├── gradle.properties
└── LICENSE                       # GPL-3.0
```

## Building the Rust native library

From the `rust/` directory:

```bash
# ARM64
cargo ndk -t arm64-v8a -o ../app/src/main/jniLibs build --release

# ARM32
cargo ndk -t armeabi-v7a -o ../app/src/main/jniLibs build --release
```

Or use the helper script:

```bash
./scripts/build-native.sh
```

This produces:

```
app/src/main/jniLibs/
├── arm64-v8a/libssmeta_native.so
└── armeabi-v7a/libssmeta_native.so
```

## Building the Android application

1. Open the project root in Android Studio, or use the Gradle wrapper:
   ```bash
   ./gradlew assembleDebug
   ```
2. Install on a device/emulator:
   ```bash
   ./gradlew installDebug
   ```

If the Gradle wrapper is missing, generate it once:

```bash
gradle wrapper --gradle-version 8.2
```

## What the prototype does

- **Main screen** – Branding, honest empty-library state, Import button (UI only), navigation to Diagnostics and Settings, native library status indicator.
- **Diagnostics** – Live view of recent log entries, clear-with-confirmation, export via Android share sheet / FileProvider.
- **Settings** – Theme (system / dark / light), log level, application version, native library version, license notice. All settings persist.
- **Logging** – Thread-safe, file-backed, rotating logs under `files/logs/`. Levels DEBUG → ERROR. Never logs private user data.
- **Native bridge** – Loads `libssmeta_native.so`, exposes `nativeGetVersion()` and `nativeGetStatus()`. Failures are detected and surfaced in the UI and logs.

## What it deliberately does **not** do

- No VR / OpenXR / Vulkan rendering
- No Quest application loading or compatibility claims
- No emulation, Box64, Wine, or translation layers
- No fake statistics or decorative “compatibility indicators”

## License

GNU General Public License v3.0. See the `LICENSE` file.

## Architecture notes

- Java owns UI, lifecycle, settings, and logging.
- Rust provides only a minimal, safe JNI surface.
- Native library load is attempted early in `Application.onCreate` and is fully defensive (UnsatisfiedLinkError is caught and reported).
- Logging never blocks the UI thread; a dedicated writer thread drains a queue to disk.
- Settings use `SharedPreferences` with asynchronous `apply()`.

---

This is the foundation of SS_META. Correctness, maintainability, and honest status reporting take priority over incomplete features.
