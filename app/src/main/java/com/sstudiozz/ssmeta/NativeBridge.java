package com.sstudiozz.ssmeta;

import android.view.Surface;

/** JNI bridge to the native VTA engine. The native library reports its Cargo package version. See docs/VTA.md. */
public final class NativeBridge {

    private static final String TAG = "NativeBridge";
    private static final String LIB_NAME = "ssmeta_native";

    private static boolean libraryLoaded = false;
    private static String loadError = null;

    static {
        try {
            System.loadLibrary(LIB_NAME);
            libraryLoaded = true;
            Logger.info(TAG, "Loaded native library: " + LIB_NAME);
        } catch (UnsatisfiedLinkError e) {
            libraryLoaded = false;
            loadError = e.getMessage();
            Logger.error(TAG, "Failed to load native library: " + LIB_NAME, e);
        }
    }

    private NativeBridge() {}

    /** Reports the result of the one-time static library load attempt. */
    public static boolean loadLibrary() { return libraryLoaded; }

    public static boolean isLibraryLoaded() { return libraryLoaded; }
    public static String getLoadError() { return loadError; }

    public static String getNativeVersion() {
        if (!libraryLoaded) return "unavailable";
        try { return nativeGetVersion(); } catch (Throwable t) { return "error"; }
    }

    public static String getDeviceIdentity() {
        if (!libraryLoaded) return "library_not_loaded";
        try { return nativeGetDeviceIdentity(); } catch (Throwable t) { return "error"; }
    }

    /** Structured local VTA system descriptor; not a Meta server identity. */
    public static String getRuntimeSystemProperties() {
        if (!libraryLoaded) return "library_not_loaded";
        try { return nativeGetRuntimeSystemProperties(); } catch (Throwable t) { return "error"; }
    }

    public static String getSystemProperties() {
        if (!libraryLoaded) return "library_not_loaded";
        try { return nativeGetSystemProperties(); } catch (Throwable t) { return "error"; }
    }

    public static String setDeviceProfile(String profileId) {
        if (!libraryLoaded) return "library_not_loaded";
        try { return nativeSetDeviceProfile(profileId); } catch (Throwable t) { return "error: " + t.getMessage(); }
    }

    public static String getNativeStatus() {
        if (!libraryLoaded) return "library_not_loaded";
        try { return nativeGetStatus(); } catch (Throwable t) { return "error"; }
    }

    public static String engineInit() {
        if (!libraryLoaded) return "library_not_loaded";
        try {
            String r = nativeEngineInit();
            Logger.info(TAG, "engineInit: " + r);
            return r;
        } catch (Throwable t) {
            Logger.error(TAG, "engineInit failed", t);
            return "error: " + t.getMessage();
        }
    }

    public static void engineShutdown() {
        if (!libraryLoaded) return;
        try { nativeEngineShutdown(); } catch (Throwable t) { Logger.error(TAG, "engineShutdown failed", t); }
    }

    public static String beginSession() {
        if (!libraryLoaded) return "library_not_loaded";
        try { return nativeBeginSession(); } catch (Throwable t) { return "error"; }
    }

    public static void endSession() {
        if (!libraryLoaded) return;
        try { nativeEndSession(); } catch (Throwable t) { Logger.error(TAG, "endSession failed", t); }
    }

    public static String capabilities() {
        if (!libraryLoaded) return "library_not_loaded";
        try { return nativeCapabilities(); } catch (Throwable t) { return "error"; }
    }

    /** Store capabilities probed from Android; hardware support is not GPU initialization. */
    public static void setDetectedCapabilities(
            boolean vulkan, boolean gles3, boolean rotationVector) {
        if (!libraryLoaded) return;
        try {
            nativeSetDetectedCapabilities(vulkan, gles3, rotationVector);
        } catch (Throwable t) {
            Logger.error(TAG, "setDetectedCapabilities failed", t);
        }
    }

    public static String extensionReport() {
        if (!libraryLoaded) return "library_not_loaded";
        try { return nativeExtensionReport(); } catch (Throwable t) { return "error"; }
    }

    public static String attachGraphicsSurface(Surface surface, boolean preferVulkan) {
        if (!libraryLoaded || surface == null) return "graphics_error: native library or surface unavailable";
        try { return nativeAttachGraphicsSurface(surface, preferVulkan); }
        catch (Throwable t) { return "graphics_error: " + t.getMessage(); }
    }

    public static boolean drawGraphicsFrame() {
        if (!libraryLoaded) return false;
        try { return nativeDrawGraphicsFrame(); } catch (Throwable t) { return false; }
    }

    public static void detachGraphicsSurface() {
        if (!libraryLoaded) return;
        try { nativeDetachGraphicsSurface(); } catch (Throwable t) { Logger.error(TAG, "detach graphics failed", t); }
    }

    public static String selectGraphics(boolean preferVulkan) {
        if (!libraryLoaded) return "library_not_loaded";
        try { return nativeSelectGraphics(preferVulkan); } catch (Throwable t) { return "error"; }
    }

    public static void setStick(int stick, float dx, float dy, float radius) {
        if (!libraryLoaded) return;
        try { nativeSetStick(stick, dx, dy, radius); } catch (Throwable t) { Logger.error(TAG, "setStick failed", t); }
    }

    public static void releaseStick(int stick) {
        if (!libraryLoaded) return;
        try { nativeReleaseStick(stick); } catch (Throwable t) { Logger.error(TAG, "releaseStick failed", t); }
    }

    public static float getStickX(int stick) {
        if (!libraryLoaded) return 0f;
        try { return nativeGetStickX(stick); } catch (Throwable t) { return 0f; }
    }

    public static float getStickY(int stick) {
        if (!libraryLoaded) return 0f;
        try { return nativeGetStickY(stick); } catch (Throwable t) { return 0f; }
    }

    public static void setButton(int button, boolean pressed) {
        if (!libraryLoaded) return;
        try { nativeSetButton(button, pressed); } catch (Throwable t) { Logger.error(TAG, "setButton failed", t); }
    }

    public static void updateMotion(float rx, float ry, float rz, float rw, long timestampNs) {
        if (!libraryLoaded) return;
        try { nativeUpdateMotion(rx, ry, rz, rw, timestampNs); } catch (Throwable t) { Logger.error(TAG, "updateMotion failed", t); }
    }

    public static void recalibrateMotion() {
        if (!libraryLoaded) return;
        try { nativeRecalibrateMotion(); } catch (Throwable t) { Logger.error(TAG, "recalibrateMotion failed", t); }
    }

    public static float getHeadYaw() {
        if (!libraryLoaded) return 0f;
        try { return nativeGetHeadYaw(); } catch (Throwable t) { return 0f; }
    }

    public static float getHeadPitch() {
        if (!libraryLoaded) return 0f;
        try { return nativeGetHeadPitch(); } catch (Throwable t) { return 0f; }
    }

    /** Apply a drag delta to the simulated two-axis mobile head pose. */
    public static void applyTouchHeadSwipe(float dxPixels, float dyPixels, float degreesPerPixel) {
        if (!libraryLoaded) return;
        try { nativeApplyTouchHeadSwipe(dxPixels, dyPixels, degreesPerPixel); }
        catch (Throwable t) { Logger.error(TAG, "applyTouchHeadSwipe failed", t); }
    }

    public static void resetTouchHeadPose() {
        if (!libraryLoaded) return;
        try { nativeResetTouchHeadPose(); } catch (Throwable t) { Logger.error(TAG, "resetTouchHeadPose failed", t); }
    }

    public static float getTouchHeadYaw() {
        if (!libraryLoaded) return 0f;
        try { return nativeGetTouchHeadYaw(); } catch (Throwable t) { return 0f; }
    }

    public static float getTouchHeadPitch() {
        if (!libraryLoaded) return 0f;
        try { return nativeGetTouchHeadPitch(); } catch (Throwable t) { return 0f; }
    }

    public static void setMotionEnabled(boolean enabled) {
        if (!libraryLoaded) return;
        try { nativeSetMotionEnabled(enabled); } catch (Throwable t) { Logger.error(TAG, "setMotionEnabled failed", t); }
    }

    public static String initLog() {
        if (!libraryLoaded) return "";
        try { return nativeInitLog(); } catch (Throwable t) { return ""; }
    }

    private static native String nativeGetVersion();
    private static native String nativeGetStatus();
    private static native String nativeGetDeviceIdentity();
    private static native String nativeSetDeviceProfile(String profileId);
    private static native String nativeGetSystemProperties();
    private static native String nativeGetRuntimeSystemProperties();
    private static native String nativeEngineInit();
    private static native void nativeEngineShutdown();
    private static native String nativeBeginSession();
    private static native void nativeEndSession();
    private static native String nativeCapabilities();
    private static native String nativeExtensionReport();
    private static native String nativeSelectGraphics(boolean preferVulkan);
    private static native String nativeAttachGraphicsSurface(Surface surface, boolean preferVulkan);
    private static native boolean nativeDrawGraphicsFrame();
    private static native void nativeDetachGraphicsSurface();
    private static native void nativeSetDetectedCapabilities(boolean vulkan, boolean gles3, boolean rotationVector);
    private static native void nativeSetStick(int stick, float dx, float dy, float radius);
    private static native void nativeReleaseStick(int stick);
    private static native float nativeGetStickX(int stick);
    private static native float nativeGetStickY(int stick);
    private static native void nativeSetButton(int button, boolean pressed);
    private static native void nativeUpdateMotion(float rx, float ry, float rz, float rw, long timestampNs);
    private static native void nativeRecalibrateMotion();
    private static native float nativeGetHeadYaw();
    private static native float nativeGetHeadPitch();
    private static native void nativeApplyTouchHeadSwipe(float dxPixels, float dyPixels, float degreesPerPixel);
    private static native void nativeResetTouchHeadPose();
    private static native float nativeGetTouchHeadYaw();
    private static native float nativeGetTouchHeadPitch();
    private static native void nativeSetMotionEnabled(boolean enabled);
    private static native String nativeInitLog();
}
