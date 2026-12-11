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
