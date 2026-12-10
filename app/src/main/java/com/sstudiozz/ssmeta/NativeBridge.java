package com.sstudiozz.ssmeta;

/**
 * JNI bridge to the Rust native library.
 *
 * Responsibilities:
 * - Safe loading of the shared library
 * - Detection of load failures
 * - Exposure of a minimal native status/version function
 *
 * No graphics, Vulkan, OpenXR, or compatibility engine code lives here.
 */
public final class NativeBridge {

    private static final String TAG = "NativeBridge";
    private static final String LIBRARY_NAME = "ssmeta_native";

    private static boolean libraryLoaded = false;
    private static String loadError = null;

    private NativeBridge() {
        // Utility class
    }

    /**
     * Attempts to load the native library. Safe to call multiple times.
     * @return true if the library is loaded and usable.
     */
    public static synchronized boolean loadLibrary() {
        if (libraryLoaded) {
            return true;
        }
        if (loadError != null) {
            // Previous attempt already failed; do not retry endlessly.
            return false;
        }

        try {
            System.loadLibrary(LIBRARY_NAME);
            libraryLoaded = true;
            Logger.info(TAG, "System.loadLibrary(\"" + LIBRARY_NAME + "\") succeeded");
            return true;
        } catch (UnsatisfiedLinkError e) {
            loadError = e.getMessage() != null ? e.getMessage() : e.toString();
            Logger.error(TAG, "Failed to load native library: " + loadError, e);
            return false;
        } catch (Exception e) {
            loadError = e.getMessage() != null ? e.getMessage() : e.toString();
            Logger.error(TAG, "Unexpected error loading native library: " + loadError, e);
            return false;
        }
    }

    /**
     * @return true if the native library is currently loaded.
     */
    public static boolean isLibraryLoaded() {
        return libraryLoaded;
    }

    /**
     * @return the error message from the last failed load attempt, or null.
     */
    public static String getLoadError() {
        return loadError;
    }

    /**
     * Returns a version / build identification string from the native library.
     * If the library is not loaded, returns a descriptive fallback string.
     */
    public static String getNativeVersion() {
        if (!libraryLoaded) {
            return "native-unavailable";
        }
        try {
            return nativeGetVersion();
        } catch (UnsatisfiedLinkError e) {
            Logger.error(TAG, "nativeGetVersion link error", e);
            return "native-link-error";
        } catch (Exception e) {
            Logger.error(TAG, "nativeGetVersion failed", e);
            return "native-error";
        }
    }

    /**
     * Minimal native status probe.
     * Returns a short status string from Rust.
     */
    public static String getNativeStatus() {
        if (!libraryLoaded) {
            return "not-loaded";
        }
        try {
            return nativeGetStatus();
        } catch (UnsatisfiedLinkError e) {
            Logger.error(TAG, "nativeGetStatus link error", e);
            return "link-error";
        } catch (Exception e) {
            Logger.error(TAG, "nativeGetStatus failed", e);
            return "error";
        }
    }

    // -------------------------------------------------------------------------
    // Native method declarations (implemented in Rust)
    // -------------------------------------------------------------------------

    private static native String nativeGetVersion();

    private static native String nativeGetStatus();
}
