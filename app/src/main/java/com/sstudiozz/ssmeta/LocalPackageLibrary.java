package com.sstudiozz.ssmeta;

import android.content.ContentResolver;
import android.content.Context;
import android.content.SharedPreferences;
import android.content.pm.ApplicationInfo;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.UUID;

/**
 * Private inventory for APKs supplied by the user.
 *
 * Importing only copies and inspects a package. It does not install, launch,
 * decrypt, authenticate, or retrieve software from a third-party store.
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

    public static final class PackageEntry {
        public final String name;
        public final String packageName;
        public final String version;
        public final long versionCode;
        public final String fileName;
        public final long bytes;

        private PackageEntry(JSONObject item) {
            name = item.optString("name", "Unknown app");
            packageName = item.optString("package", "unknown");
            version = item.optString("version", "unknown");
            versionCode = item.optLong("versionCode", 0L);
            fileName = item.optString("file", "");
            bytes = item.optLong("bytes", 0L);
        }

        public String getFormattedSize() {
            if (bytes >= 1024L * 1024L) {
                return String.format(java.util.Locale.US, "%.1f MB", bytes / (1024.0 * 1024.0));
            }
            if (bytes >= 1024L) {
                return String.format(java.util.Locale.US, "%.0f KB", bytes / 1024.0);
            }
            return bytes + " B";
        }
    }

    public static ImportResult importArchive(Context context, Uri uri) {
        Context appContext = context.getApplicationContext();
        File directory = getLibraryDirectory(appContext);
        if (!directory.exists() && !directory.mkdirs()) {
            return new ImportResult(false, "Could not create the private library folder.");
        }

        File temporary = new File(directory, "import-" + UUID.randomUUID() + ".part");
        File destination = null;
        boolean metadataSaved = false;
        try {
            ContentResolver resolver = appContext.getContentResolver();
            InputStream source = resolver.openInputStream(uri);
            if (source == null) {
                return new ImportResult(false, "The selected file could not be opened.");
            }

            long total = 0L;
            try (InputStream input = source;
                 FileOutputStream output = new FileOutputStream(temporary)) {
                byte[] buffer = new byte[64 * 1024];
                int read;
                while ((read = input.read(buffer)) != -1) {
                    total += read;
                    if (total > MAX_ARCHIVE_BYTES) {
                        return new ImportResult(false, "APK is larger than the 2 GiB import limit.");
                    }
                    output.write(buffer, 0, read);
                }
                output.getFD().sync();
            }

            if (total == 0L) {
                return new ImportResult(false, "The selected file is empty.");
            }

            PackageManager pm = appContext.getPackageManager();
            PackageInfo info = pm.getPackageArchiveInfo(temporary.getAbsolutePath(), 0);
            if (info == null || info.packageName == null || info.applicationInfo == null) {
                return new ImportResult(false, "This file is not a readable Android APK.");
            }

            long versionCode = Build.VERSION.SDK_INT >= Build.VERSION_CODES.P
                    ? info.getLongVersionCode() : info.versionCode;
            ApplicationInfo appInfo = info.applicationInfo;
            appInfo.sourceDir = temporary.getAbsolutePath();
            appInfo.publicSourceDir = temporary.getAbsolutePath();
            CharSequence label = pm.getApplicationLabel(appInfo);
            String appName = label == null ? info.packageName : label.toString();

            String safePackage = info.packageName.replaceAll("[^A-Za-z0-9_.-]", "_");
            destination = new File(directory,
                    safePackage + "-" + versionCode + "-" + UUID.randomUUID() + ".apk");
            // Both files are in the same private directory, so renameTo avoids
            // requiring java.nio.file (which is unavailable on older Android).
            if (!temporary.renameTo(destination)) {
                return new ImportResult(false, "Could not move the imported APK into the library.");
            }

            JSONArray existing = readItems(appContext);
            JSONArray updated = new JSONArray();
            List<String> replacedFiles = new ArrayList<>();
            for (int i = 0; i < existing.length(); i++) {
                JSONObject old = existing.optJSONObject(i);
                if (old == null) continue;
                boolean duplicate = info.packageName.equals(old.optString("package"))
                        && versionCode == old.optLong("versionCode", -1L);
                if (duplicate) {
                    replacedFiles.add(old.optString("file", ""));
                } else {
                    updated.put(old);
                }
            }

            JSONObject record = new JSONObject();
            record.put("name", appName);
            record.put("package", info.packageName);
            record.put("version", info.versionName == null ? "unknown" : info.versionName);
            record.put("versionCode", versionCode);
            record.put("file", destination.getName());
            record.put("bytes", total);
            updated.put(record);

            SharedPreferences preferences = appContext.getSharedPreferences(
                    PREFS, Context.MODE_PRIVATE);
            boolean saved = preferences.edit().putString(KEY_ITEMS, updated.toString()).commit();
            if (!saved) {
                // Keep the prior inventory intact if its metadata could not be saved.
                //noinspection ResultOfMethodCallIgnored
                destination.delete();
                return new ImportResult(false, "Could not save the local library index.");
            }
            metadataSaved = true;

            for (String oldFileName : replacedFiles) {
                File oldFile = getStoredFile(appContext, oldFileName);
                if (oldFile != null && !oldFile.equals(destination)) {
                    //noinspection ResultOfMethodCallIgnored
                    oldFile.delete();
                }
            }

            Logger.info("LocalPackageLibrary", "Imported a local APK into the private inventory");
            return new ImportResult(true,
                    appName + " added to the local inventory. Install and launch support are not implemented.");
        } catch (Exception e) {
            if (!metadataSaved && destination != null && destination.exists()) {
                //noinspection ResultOfMethodCallIgnored
                destination.delete();
            }
            Logger.error("LocalPackageLibrary", "APK import failed", e);
            return new ImportResult(false, "Import failed: " + e.getClass().getSimpleName());
        } finally {
            if (temporary.exists()) {
                //noinspection ResultOfMethodCallIgnored
                temporary.delete();
            }
        }
    }

    public static List<PackageEntry> getEntries(Context context) {
        JSONArray items = readItems(context.getApplicationContext());
        List<PackageEntry> entries = new ArrayList<>();
        for (int i = 0; i < items.length(); i++) {
            JSONObject item = items.optJSONObject(i);
            if (item == null) continue;
            File file = getStoredFile(context, item.optString("file", ""));
            if (file != null && file.isFile()) entries.add(new PackageEntry(item));
        }
        Collections.sort(entries, (left, right) ->
                left.name.compareToIgnoreCase(right.name));
        return entries;
    }

    public static boolean remove(Context context, PackageEntry entry) {
        if (entry == null) return false;
        Context appContext = context.getApplicationContext();
        File file = getStoredFile(appContext, entry.fileName);
        if (file == null || !file.isFile()) return false;

        JSONArray items = readItems(appContext);
        JSONArray updated = new JSONArray();
        boolean found = false;
        for (int i = 0; i < items.length(); i++) {
            JSONObject item = items.optJSONObject(i);
            if (item == null) continue;
            if (entry.fileName.equals(item.optString("file"))) {
                found = true;
            } else {
                updated.put(item);
            }
        }
        if (!found) return false;

        boolean saved = appContext.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
                .edit().putString(KEY_ITEMS, updated.toString()).commit();
        if (!saved) return false;

        boolean deleted = file.delete();
        Logger.info("LocalPackageLibrary", "Removed a local inventory entry; file_deleted=" + deleted);
        // The index entry is gone even when Android refuses to reclaim the file.
        return true;
    }

    public static String getSummary(Context context) {
        List<PackageEntry> entries = getEntries(context);
        if (entries.isEmpty()) return "No local APKs imported.";
        StringBuilder out = new StringBuilder();
        out.append(entries.size()).append(" imported package");
        if (entries.size() != 1) out.append('s');
        out.append("\n\n");
        for (PackageEntry item : entries) {
            out.append(item.name).append("\n")
                    .append(item.packageName).append(" · v").append(item.version)
                    .append(" · ").append(item.getFormattedSize()).append("\n\n");
        }
        return out.toString().trim();
    }

    public static int getCount(Context context) {
        return getEntries(context).size();
    }

    private static File getLibraryDirectory(Context context) {
        return new File(context.getFilesDir(), "local-library");
    }

    private static File getStoredFile(Context context, String fileName) {
        if (fileName == null || !fileName.matches("[A-Za-z0-9_.-]+\\.apk")) return null;
        try {
            File root = getLibraryDirectory(context).getCanonicalFile();
            File candidate = new File(root, fileName).getCanonicalFile();
            if (!root.equals(candidate.getParentFile())) return null;
            return candidate;
        } catch (Exception ignored) {
            return null;
        }
    }

    private static JSONArray readItems(Context context) {
        String raw = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
                .getString(KEY_ITEMS, "[]");
        try {
            return new JSONArray(raw);
        } catch (JSONException ignored) {
            Logger.warn("LocalPackageLibrary", "Local library index was invalid; using an empty index");
            return new JSONArray();
        }
    }
}
