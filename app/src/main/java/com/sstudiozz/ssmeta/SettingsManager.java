package com.sstudiozz.ssmeta;

import android.content.Context;
import android.content.SharedPreferences;

/**
 * Persistent application settings.
 * All values are stored in SharedPreferences and survive process death.
 */
public final class SettingsManager {

    private static final String PREFS_NAME = "ssmeta_settings";

    private static final String KEY_THEME = "theme";
    private static final String KEY_LOG_LEVEL = "log_level";

    public static final String THEME_SYSTEM = "system";
    public static final String THEME_DARK = "dark";
    public static final String THEME_LIGHT = "light";

    private SettingsManager() {
        // Utility
    }

    private static SharedPreferences prefs(Context context) {
        return context.getApplicationContext()
                .getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE);
    }

    // -------------------------------------------------------------------------
    // Theme
    // -------------------------------------------------------------------------

    public static String getTheme(Context context) {
        return prefs(context).getString(KEY_THEME, THEME_SYSTEM);
    }

    public static void setTheme(Context context, String theme) {
        if (theme == null) {
            theme = THEME_SYSTEM;
        }
        prefs(context).edit().putString(KEY_THEME, theme).apply();
        Logger.info("SettingsManager", "Theme set to " + theme);
    }

    // -------------------------------------------------------------------------
    // Log level
    // -------------------------------------------------------------------------

    public static String getLogLevel(Context context) {
        return prefs(context).getString(KEY_LOG_LEVEL, LogEntry.Level.DEBUG.name());
    }

    public static void setLogLevel(Context context, String levelName) {
        if (levelName == null) {
            levelName = LogEntry.Level.DEBUG.name();
        }
        prefs(context).edit().putString(KEY_LOG_LEVEL, levelName).apply();

        try {
            LogEntry.Level level = LogEntry.Level.valueOf(levelName);
            Logger.setMinLevel(level);
        } catch (IllegalArgumentException e) {
            Logger.warn("SettingsManager", "Unknown log level: " + levelName);
        }
        Logger.info("SettingsManager", "Log level set to " + levelName);
    }
}
