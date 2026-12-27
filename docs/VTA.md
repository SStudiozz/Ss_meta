# VTA architecture and implementation status

VTA is the Rust component inside SS_META. It is an experimental, in-process compatibility foundation, not a complete Quest runtime.

## Android host

The Android app currently provides:

- A private APK inventory. It imports a user-selected APK, reads its package name/version/label, displays the record, and supports removing the stored copy.
- A confirmation setting and background import worker so large files do not block the UI thread.
- A local Quest profile selector (Quest 2, Quest Pro, Quest 3, Quest 3S). The selected profile is descriptive metadata scoped to VTA.
- Persisted mono/stereo display-mode and 25–100% render-scale preferences. The render-scale preference is applied by the Graphics Test screen to the actual Android SurfaceView buffer; mono/stereo remains configuration groundwork and is not yet used to create XR views.
- A passive BLE diagnostic scan that displays advertised names, RSSI, and service UUIDs.
- An optional Android rotation-vector sensor feed into VTA's internal orientation input while the home screen is active.

Importing an APK does not install or launch it. Split-package handling, app execution, and compatibility translation are not implemented.

## Native input

The Rust input subsystem contains normalized left/right stick state, button state, and quaternion-based orientation calculations. Android's `TYPE_ROTATION_VECTOR` sensor can feed orientation samples into that internal state when enabled.

This input path is not yet connected to an OpenXR `xrLocateViews` / action-state implementation or an Android compositor. Position tracking, hand tracking, controller hardware emulation, and game-facing touch overlays remain unimplemented.

## Touchscreen virtual head pose (new)

A separate Rust tracking module, `tracking::head_pose`, now models orientation-only mobile head input. It stores yaw and pitch in degrees, applies touch-drag deltas, wraps yaw, clamps pitch to ±85°, supports recentering, and converts the result to a quaternion for the future OpenXR view-location path. Positive horizontal drag turns right; an upward drag looks up. The Android JNI bridge exposes apply/reset/read methods. The Graphics Test surface currently acts as a touchpad and displays the current yaw/pitch values; tapping the bottom readout recenters the pose.

This is a prototype input path only: the pose is not yet consumed by `xrLocateViews` (which is not implemented), and the Graphics Test clear-only renderer does not visually rotate a 3D scene. The optional gyroscope path remains separate and is not used by this touchscreen mode. Unit tests cover swipe direction, pitch limits, yaw wrapping, recentering, and invalid inputs.

## OpenXR ABI subset

The native library contains a limited OpenXR-shaped C ABI subset for loader negotiation, instance creation/destruction, system lookup, system properties, and procedure lookup. It intentionally reports no graphics limits or tracking capability through the C ABI.

The subset is not yet a complete, installable Android OpenXR runtime. Runtime package discovery/manifest registration, full command coverage, session/view/action APIs, graphics binding, and Android loader end-to-end tests are still missing. Merely packaging the library in the SS_META APK does not make other apps discover it as their OpenXR runtime.

## Graphics

At startup, `DeviceCapabilities` asks Android for its advertised Vulkan hardware feature, OpenGL ES version, and rotation-vector sensor. The Rust engine uses those results for honest backend selection; unknown or missing probes are treated as unavailable rather than assumed present.

The **Graphics Test** screen exercises a real Android output surface. Java owns a `SurfaceView`; JNI acquires its `ANativeWindow`; the native presenter tries Vulkan first and falls back to EGL/OpenGL ES 3. The selected render scale changes the `SurfaceView` buffer dimensions with `SurfaceHolder.setFixedSize()`. Consequently the Vulkan swapchain or EGL window surface is created against the smaller buffer, and Android's hardware compositor scales that buffer to the unchanged on-screen view. Changing the slider while the test screen is open reallocates the surface buffer and reattaches the presenter. At 50%, for example, each buffer dimension is half-size and the pixel count is one quarter of the 100% buffer.

This is a real reduced-resolution presentation target for the host smoke test, not a generic offscreen render target. It reduces work only for rendering directed into this scaled Android surface. It does not yet scale a third-party game's XR eye render targets: the OpenXR session, XR swapchain allocation, and compositor pipeline are not implemented. The mono/stereo selector is also not wired to separate eye views.

The activity must be run on a real Android device to confirm the device driver's runtime behavior; GitHub CI only verifies the ARM builds.

The Graphics Test activity also uses Android sticky immersive fullscreen: it hides only the status and navigation bars, allows transient system bars to be revealed with an edge swipe, and reapplies immersive mode when the activity regains focus. Hardware volume keys and Android's volume UI are not intercepted.

## Local Quest profiles

The Quest 2, Quest Pro, Quest 3, and Quest 3S profiles are local VTA metadata only. They do not:

- change Android's real `Build.*` properties;
- generate a serial number, account identity, or attestation;
- impersonate a headset over Bluetooth;
- register the phone with Meta; or
- grant access to Store purchases or protected APK downloads.

## Bluetooth diagnostics

The Diagnostics screen performs a short, passive BLE scan. It displays names, signal strength, and service UUIDs when advertised. A device address is used only in memory to de-duplicate results; it is not displayed or saved. The scanner does not pair, connect to GATT, or advertise a fabricated device identity.

## Tests

Run native tests with:

```bash
cargo test --manifest-path rust/Cargo.toml
```

Tests cover the local engine lifecycle, internal session-state transitions, input normalization, motion math, profile selection, extension metadata, and the currently implemented OpenXR ABI subset. Passing these tests does not demonstrate Quest APK execution or system-runtime compatibility.

## OpenXR graphics API negotiation

The app-local OpenXR ABI now enumerates `XR_KHR_opengl_es_enable` and
`XR_KHR_vulkan_enable` only when Android's startup feature probe reports the
corresponding API. Instance creation validates and records requested graphics
extensions. The runtime dispatches `xrGetOpenGLESGraphicsRequirementsKHR` and
`xrGetVulkanGraphicsRequirementsKHR` only for extensions enabled on that
instance, and validates the instance/system handles and output structure types.

The current advertised minimum/maximum API ranges are deliberately conservative:
OpenGL ES 3.0 and Vulkan 1.0. Android's package feature flags do not identify the
actual EGL context version or Vulkan physical-device version, so the runtime
must query those from a real context/device before widening these ranges.

The Vulkan extension query functions are present as well. They currently report
an empty runtime-required instance/device extension list, and the graphics-device
query uses the first physical device returned by the Android Vulkan loader. A
multi-GPU device-selection policy and validation against the active compositor
device are still required.

This remains only the OpenXR graphics-extension negotiation layer plus a separate host-side graphics smoke test. The required graphics-binding structures in `xrCreateSession`, OpenXR swapchain image allocation/enumeration/acquire/wait/release, frame timing, compositor submission, and transfer of application-rendered images to the phone display are not implemented. Therefore this prototype must not be treated as a complete, production OpenXR graphics runtime or used to launch third-party XR games yet.
