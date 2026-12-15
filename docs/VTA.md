# VTA 0.4.0 — OpenXR → Vulkan/GLES + Meta → phone

## OpenXR-shaped graphics path
- `openxr_bridge`: mono view, swapchain, frame wait/begin/end, composition layers
- `graphics::VulkanPath` / `GlesPath`: select → attach ANativeWindow → try device/context
- `XR_KHR_vulkan_enable` → VkSurfaceKHR(ANativeWindow)
- `XR_KHR_opengl_es_enable` → EGLSurface(ANativeWindow)

GPU create is **not linked** — `try_init` never fakes success.

## Meta → phone
| Meta idea | Phone |
|-----------|-------|
| Head tracking | Rotation vector |
| Controllers | Virtual sticks/buttons |
| Hand / boundary / passthrough / foveation | Unavailable |
| Stereo views | Forced mono |

```bash
cd rust && cargo test
```


## App-local OpenXR C ABI prototype

The Rust library now exports a small OpenXR 1.0-shaped C ABI subset: `xrCreateInstance`, `xrDestroyInstance`, `xrGetInstanceProcAddr`, `xrGetSystem`, and `xrGetSystemProperties`. The C structure field order and constants follow the Khronos OpenXR-SDK header.

This is not yet a loader-discoverable OpenXR runtime: runtime JSON discovery and loader/runtime negotiation are not implemented. It also deliberately reports zero graphics limits and no tracking capability because there is not yet a connected Android compositor/swapchain or end-to-end sensor path. The local Quest profile name is descriptive only; vendor ID remains zero and no Meta account, device attestation, or server identity is claimed.


## Components not yet compiled into the native API

The current branch does not contain the source modules for the touch-controller editor, phone sensor/view conversion, or the frame/composition/swapchain bridge. Those unfinished modules are intentionally not exported by the crate until their implementations exist. Vulkan and GLES selection are state-only; surface attachment and device/context creation return explicit `NotImplemented` errors.


## Quest 3 reference target and BLE diagnostics

SS_META selects the **Meta Quest 3** as its default local compatibility profile. The
profile is an in-process VTA descriptor used for app/runtime compatibility work; it
does not change Android's real Build properties, create Meta credentials, register a
headset with Meta, or prove that Horizon will pair with the phone.

The Android Diagnostics screen includes a short passive Bluetooth Low Energy scan.
It lists advertised device names, signal strength (RSSI), and service UUIDs when
broadcast. Device addresses are used only in memory to de-duplicate scan results;
they are not displayed or written to logs. On Android 12+, the scan requests Nearby
Devices permissions. On Android 6–11, it requests Location permission and requires
Location Services to be enabled for BLE discovery.

The diagnostic scanner does not pair with devices, connect to GATT services, or
advertise a fabricated Quest identity. Bluetooth discovery is only one part of
headset setup; a scan result does not establish Meta pairing or server authorization.
