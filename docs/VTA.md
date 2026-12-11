# VTA — VR To Android

Version: **0.3.0**

## 0.3.0 — Controller editor & native input

### Implemented + unit tested (Rust)

- Versioned controller profiles (JSON, normalized coords)
- Control types: button, joystick, trigger, touchpad
- Editor ops: add/remove/move/resize/rotate/opacity/visibility/action/duplicate/z-order
- OpenXR-style action path registry (boolean/float/vector2; pose unsupported)
- Multi-pointer touch router with ownership, z-index hit-test, cancel-all
- Profile validation and v1→v2 migration

**Tests:** `cargo test` → **25 passed** (15 controller + 10 engine)

### Java controller editor

- Landscape canvas, drag move, opacity/size inspectors
- Add/delete/duplicate controls; profile create/rename/duplicate/delete/import/export
- App-private storage; import refuses invalid JSON without overwrite

### JNI boundary

Profile JSON handoff + event-driven `nativeInjectTouchBatch` (not per-frame axis polling).
Touch *delivery* still from Java View; *processing* is Rust.

### Not claimed

System OpenXR runtime, real GPU present, Quest APK compatibility, pose tracking.
