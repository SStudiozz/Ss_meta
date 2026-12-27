package com.sstudiozz.ssmeta;

import android.content.Context;
import android.content.SharedPreferences;

/** Persistent settings for features that are currently implemented. */
public final class SettingsManager {

    private static final String PREFS_NAME = "ssmeta_settings";
    private static final String KEY_LOG_LEVEL = "log_level";
    private static final String KEY_LOG_TO_FILE = "log_to_file";
    private static final String KEY_LOG_RETENTION_DAYS = "log_retention_days";
    private static final String KEY_VERBOSE_DIAGNOSTICS = "verbose_diagnostics";
    private static final String KEY_SHOW_NATIVE_STATUS = "show_native_status";
    private static final String KEY_CONFIRM_IMPORT = "confirm_import";
    private static final String KEY_KEEP_SCREEN_ON = "keep_screen_on";
    private static final String KEY_MOTION_INPUT_ENABLED = "motion_input_enabled";
    private static final String KEY_DEVICE_PROFILE = "virtual_device_profile";
    private static final String KEY_DISPLAY_MODE = "display_mode";
    private static final String KEY_RENDER_SCALE_PERCENT = "render_scale_percent";

    private SettingsManager() {}

    private static SharedPreferences prefs(Context context) {
        return context.getApplicationContext()
                .getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE);
    }

    public static String getLogLevel(Context context) {
        return prefs(context).getString(KEY_LOG_LEVEL, LogEntry.Level.INFO.name());
    }

    public static LogEntry.Level getEffectiveLogLevel(Context context) {
        if (isVerboseDiagnostics(context)) return LogEntry.Level.DEBUG;
        try {
            return LogEntry.Level.valueOf(getLogLevel(context));
        } catch (Exception ignored) {
            return LogEntry.Level.INFO;
        }
    }

    public static void setLogLevel(Context context, String levelName) {
        LogEntry.Level parsed;
        try {
            parsed = LogEntry.Level.valueOf(levelName);
        } catch (Exception ignored) {
            parsed = LogEntry.Level.INFO;
            levelName = parsed.name();
        }
        prefs(context).edit().putString(KEY_LOG_LEVEL, levelName).apply();
        if (!isVerboseDiagnostics(context)) Logger.setMinLevel(parsed);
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
        days = Math.max(1, Math.min(days, 90));
        prefs(context).edit().putInt(KEY_LOG_RETENTION_DAYS, days).apply();
        Logger.cleanupExpiredLogs();
        Logger.info("SettingsManager", "Log retention days: " + days);
    }

    public static boolean isVerboseDiagnostics(Context context) {
        return prefs(context).getBoolean(KEY_VERBOSE_DIAGNOSTICS, false);
    }

    public static void setVerboseDiagnostics(Context context, boolean enabled) {
        prefs(context).edit().putBoolean(KEY_VERBOSE_DIAGNOSTICS, enabled).apply();
        Logger.setMinLevel(getEffectiveLogLevel(context));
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

    public static boolean isKeepScreenOn(Context context) {
        return prefs(context).getBoolean(KEY_KEEP_SCREEN_ON, false);
    }

    public static void setKeepScreenOn(Context context, boolean enabled) {
        prefs(context).edit().putBoolean(KEY_KEEP_SCREEN_ON, enabled).apply();
        Logger.info("SettingsManager", "Keep screen on: " + enabled);
    }

    public static boolean isMotionInputEnabled(Context context) {
        return prefs(context).getBoolean(KEY_MOTION_INPUT_ENABLED, false);
    }

    public static void setMotionInputEnabled(Context context, boolean enabled) {
        prefs(context).edit().putBoolean(KEY_MOTION_INPUT_ENABLED, enabled).apply();
        Logger.info("SettingsManager", "Phone orientation input: " + enabled);
    }

    public static String getDeviceProfile(Context context) {
        return prefs(context).getString(KEY_DEVICE_PROFILE, "quest3");
    }

    public static String getDisplayMode(Context context) {
        String mode = prefs(context).getString(KEY_DISPLAY_MODE, "stereo");
        return "mono".equals(mode) ? "mono" : "stereo";
    }

    public static void setDisplayMode(Context context, String mode) {
        if (!"mono".equals(mode) && !"stereo".equals(mode)) return;
        prefs(context).edit().putString(KEY_DISPLAY_MODE, mode).apply();
        Logger.info("SettingsManager", "Display mode preference: " + mode);
    }

    public static int getRenderScalePercent(Context context) {
        return Math.max(25, Math.min(100, prefs(context).getInt(KEY_RENDER_SCALE_PERCENT, 70)));
    }

    public static void setRenderScalePercent(Context context, int percent) {
        percent = Math.max(25, Math.min(100, percent));
        prefs(context).edit().putInt(KEY_RENDER_SCALE_PERCENT, percent).apply();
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
}
