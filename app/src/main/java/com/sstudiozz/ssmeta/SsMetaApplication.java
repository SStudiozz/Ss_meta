package com.sstudiozz.ssmeta;

import android.app.Application;

/**
 * Application entry point.
 * Initializes logging, loads the native Rust library, and applies the
 * selected local compatibility profile.
 */
public class SsMetaApplication extends Application {

    private static final String TAG = "SsMetaApplication";
    private static SsMetaApplication instance;

    @Override
    public void onCreate() {
        super.onCreate();
        instance = this;

        Logger.init(this);
        Logger.info(TAG, "SS_META Application starting");
        Logger.info(TAG, "Version: " + BuildConfig.VERSION_NAME + " (" + BuildConfig.VERSION_CODE + ")");

        boolean nativeOk = NativeBridge.loadLibrary();
        if (nativeOk) {
            String nativeVersion = NativeBridge.getNativeVersion();
            String selectedProfile = SettingsManager.getDeviceProfile(this);
            String profileResult = NativeBridge.setDeviceProfile(selectedProfile);
            Logger.info(TAG, "Native library loaded successfully. Version: " + nativeVersion);
            Logger.info(TAG, "Applied local device profile: " + profileResult);
            String deviceCapabilities = DeviceCapabilities.detectAndApply(this);
            Logger.info(TAG, "Detected Android capabilities: " + deviceCapabilities);
            String engineStatus = NativeBridge.engineInit();
            Logger.info(TAG, "Local VTA core initialization: " + engineStatus);
        } else {
            Logger.error(TAG, "Native library failed to load. Native features unavailable.");
        }
    }

    public static SsMetaApplication getInstance() {
        return instance;
    }
}
