package com.sstudiozz.ssmeta;

import android.app.Application;
import android.util.Log;

/**
 * Application entry point.
 * Initializes the centralized logger and attempts to load the native Rust library.
 */
public class SsMetaApplication extends Application {

    private static final String TAG = "SsMetaApplication";
    private static SsMetaApplication instance;

    @Override
    public void onCreate() {
        super.onCreate();
        instance = this;

        // Initialize logger first so all subsequent operations can be logged.
        Logger.init(this);

        Logger.info(TAG, "SS_META Application starting");
        Logger.info(TAG, "Version: " + BuildConfig.VERSION_NAME + " (" + BuildConfig.VERSION_CODE + ")");

        // Attempt to load native library early so failures are visible.
        boolean nativeOk = NativeBridge.loadLibrary();
        if (nativeOk) {
            String nativeVersion = NativeBridge.getNativeVersion();
            Logger.info(TAG, "Native library loaded successfully. Version: " + nativeVersion);
        } else {
            Logger.error(TAG, "Native library failed to load. Native features unavailable.");
        }
    }

    public static SsMetaApplication getInstance() {
        return instance;
    }
}
