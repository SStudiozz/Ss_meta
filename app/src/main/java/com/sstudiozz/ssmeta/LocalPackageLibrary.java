package com.sstudiozz.ssmeta;

import android.content.ContentResolver;
import android.content.Context;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.net.Uri;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.util.Locale;

/**
 * Private inventory for APKs supplied by the user.
 *
 * This is deliberately not a Meta Store client: it does not authenticate to Meta,
 * retrieve purchases, defeat package protection, install apps, or launch them.
 */
public final class LocalPackageLibrary {
    private static final String PREFS = "ssmeta_local_library";
    private static final String KEY_ITEMS = "items";
    private static final long MAX_ARCHIVE_BYTES = 2L * 1024L * 1024L * 1024L;

    private LocalPackageLibrary() {}

    public static final class ImportResult {
        public final boolean success;
        public final String message;

        private ImportResult(boolean success, String message) {
            this.success = success;
            this.message = message;
        }
    }

    public static ImportResult importArchive(Context context, Uri uri) {
        File directory = new File(context.getFilesDir(), "local-library");
        if (!directory.exists() && !directory.mkdirs()) {
            return new ImportResult(false, "Could not create private library folder.");
        }

        File temporary = new File(directory, "import-" + System.currentTimeMillis() + ".part");
        try {
            ContentResolver resolver = context.getContentResolver();
            long total = 0;
            try (InputStream input = resolver.openInputStream(uri);
                 FileOutputStream output = new FileOutputStream(temporary)) {
                if (input == null) return new ImportResult(false, "The selected file could not be opened.");
                byte[] buffer = new byte[64 * 1024];
                int read;
                while ((read = input.read(buffer)) != -1) {
                    total += read;
                    if (total > MAX_ARCHIVE_BYTES) {
                        temporary.delete();
                        return new ImportResult(false, "APK is larger than the 2 GiB import limit.");
                    }
                    output.write(buffer, 0, read);
                }
                output.getFD().sync();
            }

            if (total == 0) {
                temporary.delete();
                return new ImportResult(false, "The selected file is empty.");
            }

            PackageManager pm = context.getPackageManager();
            PackageInfo info = pm.getPackageArchiveInfo(temporary.getAbsolutePath(), 0);
            if (info == null || info.packageName == null || info.applicationInfo == null) {
                temporary.delete();
                return new ImportResult(false, "This file is not a readable Android APK.");
            }

            ApplicationInfo appInfo = info.applicationInfo;
            appInfo.sourceDir = temporary.getAbsolutePath();
            appInfo.publicSourceDir = temporary.getAbsolutePath();
            CharSequence label = pm.getApplicationLabel(appInfo);
            String appName = label == null ? info.packageName : label.toString();
            int versionCode = info.versionCode;
            String safePackage = info.packageName.replaceAll("[^A-Za-z0-9_.-]", "_");
            File destination = new File(directory,
                    safePackage + "-" + versionCode + "-" + System.currentTimeMillis() + ".apk");
            if (!temporary.renameTo(destination)) {
                if (!temporary.renameTo(new File(directory, destination.getName()))) {
                    temporary.delete();
                    return new ImportResult(false, "Could not save the APK in the private library.");
                }
            }

            JSONObject record = new JSONObject();
            record.put("name", appName);
            record.put("package", info.packageName);
            record.put("version", info.versionName == null ? "unknown" : info.versionName);
            record.put("versionCode", versionCode);
            record.put("file", destination.getName());
            record.put("bytes", total);

            JSONArray items = readItems(context);
            JSONArray updated = new JSONArray();
            for (int i = 0; i < items.length(); i++) {
                JSONObject old = items.optJSONObject(i);
                if (old != null && !(info.packageName.equals(old.optString("package"))
                        && versionCode == old.optInt("versionCode"))) {
                    updated.put(old);
                }
            }
            updated.put(record);
            context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
                    .edit().putString(KEY_ITEMS, updated.toString()).apply();

            Logger.info("LocalPackageLibrary", "Imported local APK metadata: " + info.packageName);
            return new ImportResult(true, appName + " added to the local inventory. Launching is not implemented yet.");
        } catch (Exception e) {
            //noinspection ResultOfMethodCallIgnored
            temporary.delete();
            Logger.error("LocalPackageLibrary", "APK import failed", e);
            return new ImportResult(false, "Import failed: " + e.getClass().getSimpleName());
        }
    }

    public static String getSummary(Context context) {
        JSONArray items = readItems(context);
        if (items.length() == 0) return "No local APKs imported.";
        StringBuilder out = new StringBuilder();
        out.append(items.length()).append(" imported package");
        if (items.length() != 1) out.append('s');
        out.append("\n\n");
        for (int i = 0; i < items.length(); i++) {
            JSONObject item = items.optJSONObject(i);
            if (item == null) continue;
            out.append(item.optString("name", item.optString("package", "Unknown app")))
                    .append("\n")
                    .append(item.optString("package", "unknown"))
                    .append(" · v").append(item.optString("version", "unknown"))
                    .append("\n\n");
        }
        return out.toString().trim();
    }

    public static int getCount(Context context) {
        return readItems(context).length();
    }

    private static JSONArray readItems(Context context) {
        String raw = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
                .getString(KEY_ITEMS, "[]");
        try {
            return new JSONArray(raw);
        } catch (JSONException ignored) {
            return new JSONArray();
        }
    }
}
