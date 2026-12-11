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
