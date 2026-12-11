package com.sstudiozz.ssmeta;

import android.content.Context;
import android.content.SharedPreferences;

/**
 * Persistent application settings.
 * Appearance/theme removed. Keys ready for future engine wiring.
 */
public final class SettingsManager {

    private static final String PREFS_NAME = "ssmeta_settings";

    private static final String KEY_LOG_LEVEL = "log_level";
    private static final String KEY_LOG_TO_FILE = "log_to_file";
    private static final String KEY_LOG_RETENTION_DAYS = "log_retention_days";
    private static final String KEY_VERBOSE_DIAGNOSTICS = "verbose_diagnostics";
    private static final String KEY_SHOW_NATIVE_STATUS = "show_native_status";
    private static final String KEY_CONFIRM_IMPORT = "confirm_import";
    private static final String KEY_AUTO_SCAN_LIBRARY = "auto_scan_library";
    private static final String KEY_KEEP_SCREEN_ON = "keep_screen_on";
    private static final String KEY_PREFER_ARM64 = "prefer_arm64";
    private static final String KEY_ANALYTICS_ENABLED = "analytics_enabled";
    private static final String KEY_CRASH_REPORTS = "crash_reports";
    private static final String KEY_DEVICE_PROFILE = "virtual_device_profile";

    private SettingsManager() {
    }

    private static SharedPreferences prefs(Context context) {
        return context.getApplicationContext()
                .getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE);
    }

    public static String getLogLevel(Context context) {
        return prefs(context).getString(KEY_LOG_LEVEL, LogEntry.Level.INFO.name());
    }

    public static void setLogLevel(Context context, String levelName) {
        if (levelName == null) {
            levelName = LogEntry.Level.INFO.name();
        }
        prefs(context).edit().putString(KEY_LOG_LEVEL, levelName).apply();
        try {
            Logger.setMinLevel(LogEntry.Level.valueOf(levelName));
        } catch (IllegalArgumentException e) {
            Logger.warn("SettingsManager", "Unknown log level: " + levelName);
        }
        Logger.info("SettingsManager", "Log level set to " + levelName);
    }

    public static boolean isLogToFile(Context context) {
        return prefs(context).getBoolean(KEY_LOG_TO_FILE, true);
    }

    public static void setLogToFile(Context context, boolean enabled) {
        prefs(context).edit().putBoolean(KEY_LOG_TO_FILE, enabled).apply();
        Logger.info("SettingsManager", "Log to file: " + enabled);
    }

    public static int getLogRetentionDays(Context context) {
        return prefs(context).getInt(KEY_LOG_RETENTION_DAYS, 7);
    }

    public static void setLogRetentionDays(Context context, int days) {
        if (days < 1) days = 1;
        if (days > 90) days = 90;
        prefs(context).edit().putInt(KEY_LOG_RETENTION_DAYS, days).apply();
        Logger.info("SettingsManager", "Log retention days: " + days);
    }

    public static boolean isVerboseDiagnostics(Context context) {
        return prefs(context).getBoolean(KEY_VERBOSE_DIAGNOSTICS, false);
    }

    public static void setVerboseDiagnostics(Context context, boolean enabled) {
        prefs(context).edit().putBoolean(KEY_VERBOSE_DIAGNOSTICS, enabled).apply();
        Logger.info("SettingsManager", "Verbose diagnostics: " + enabled);
    }

    public static boolean isShowNativeStatus(Context context) {
        return prefs(context).getBoolean(KEY_SHOW_NATIVE_STATUS, true);
    }

    public static void setShowNativeStatus(Context context, boolean enabled) {
        prefs(context).edit().putBoolean(KEY_SHOW_NATIVE_STATUS, enabled).apply();
        Logger.info("SettingsManager", "Show native status: " + enabled);
    }

    public static boolean isConfirmImport(Context context) {
        return prefs(context).getBoolean(KEY_CONFIRM_IMPORT, true);
    }

    public static void setConfirmImport(Context context, boolean enabled) {
        prefs(context).edit().putBoolean(KEY_CONFIRM_IMPORT, enabled).apply();
        Logger.info("SettingsManager", "Confirm import: " + enabled);
    }

    public static boolean isAutoScanLibrary(Context context) {
        return prefs(context).getBoolean(KEY_AUTO_SCAN_LIBRARY, false);
    }

    public static void setAutoScanLibrary(Context context, boolean enabled) {
        prefs(context).edit().putBoolean(KEY_AUTO_SCAN_LIBRARY, enabled).apply();
        Logger.info("SettingsManager", "Auto-scan library: " + enabled);
    }

    public static boolean isKeepScreenOn(Context context) {
        return prefs(context).getBoolean(KEY_KEEP_SCREEN_ON, false);
    }

    public static void setKeepScreenOn(Context context, boolean enabled) {
        prefs(context).edit().putBoolean(KEY_KEEP_SCREEN_ON, enabled).apply();
        Logger.info("SettingsManager", "Keep screen on: " + enabled);
    }

    public static boolean isPreferArm64(Context context) {
        return prefs(context).getBoolean(KEY_PREFER_ARM64, true);
    }

    public static void setPreferArm64(Context context, boolean enabled) {
        prefs(context).edit().putBoolean(KEY_PREFER_ARM64, enabled).apply();
        Logger.info("SettingsManager", "Prefer ARM64: " + enabled);
    }

    public static String getDeviceProfile(Context context) {
        return prefs(context).getString(KEY_DEVICE_PROFILE, "quest2");
    }

    public static void setDeviceProfile(Context context, String profileId) {
        if (profileId == null || !(profileId.equals("quest2") || profileId.equals("quest_pro")
                || profileId.equals("quest3") || profileId.equals("quest3s"))) {
            Logger.warn("SettingsManager", "Rejected unknown virtual device profile");
            return;
        }
        prefs(context).edit().putString(KEY_DEVICE_PROFILE, profileId).apply();
        String result = NativeBridge.setDeviceProfile(profileId);
        Logger.info("SettingsManager", "Virtual device profile: " + result);
    }

    public static boolean isAnalyticsEnabled(Context context) {
        return false;
    }

    public static void setAnalyticsEnabled(Context context, boolean enabled) {
        prefs(context).edit().putBoolean(KEY_ANALYTICS_ENABLED, false).apply();
        Logger.info("SettingsManager", "Analytics not implemented; forced off");
    }

    public static boolean isCrashReportsEnabled(Context context) {
        return false;
    }

    public static void setCrashReportsEnabled(Context context, boolean enabled) {
        prefs(context).edit().putBoolean(KEY_CRASH_REPORTS, false).apply();
        Logger.info("SettingsManager", "Crash reports not implemented; forced off");
    }
}
