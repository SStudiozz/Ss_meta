# SS_META / VTA 0.4.0

Java host + Rust **VTA** engine (GPL-3.0-or-later).

## Status

| Area | Status |
|------|--------|
| Controller editor + profiles | Implemented + tested |
| OpenXR-shaped frame / swapchain | Implemented + tested |
| Vulkan / GLES **state machine** | Implemented; **GPU create not linked** |
| Meta → phone API map | Implemented + tested |
| System OpenXR runtime | Not implemented |
| Quest APK run | Not implemented |

## Mapping (short)

- Head → rotation vector
- Controllers → on-screen sticks/buttons
- `XR_KHR_vulkan_enable` → Vulkan + ANativeWindow (pending device)
- `XR_KHR_opengl_es_enable` → EGL/GLES + ANativeWindow (pending context)
- Stereo → mono on phone

```bash
cd rust && cargo test   # 34 tests
```

See [docs/VTA.md](docs/VTA.md).
