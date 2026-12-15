package com.sstudiozz.ssmeta;

import android.content.Context;
import android.util.Log;

import java.io.BufferedWriter;
import java.io.File;
import java.io.FileWriter;
import java.io.IOException;
import java.io.PrintWriter;
import java.io.StringWriter;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.concurrent.BlockingQueue;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.atomic.AtomicBoolean;

/**
 * Centralized, thread-safe, file-backed logging system.
 *
 * - Levels: DEBUG, INFO, WARN, ERROR
 * - Every entry contains timestamp, severity, component, message, and optional exception info
 * - Writes to a rotating set of log files under the app's files directory
 * - Never blocks the calling thread for I/O (background writer thread)
 * - Bounded in-memory ring buffer for UI display
 * - Does not log private user data
 */
public final class Logger {

    private static final String TAG = "Logger";
    private static final int MAX_IN_MEMORY_ENTRIES = 500;
    private static final long MAX_LOG_FILE_BYTES = 512 * 1024; // 512 KB per file
    private static final int MAX_LOG_FILES = 3;
    private static final String LOG_FILE_PREFIX = "ssmeta_";
    private static final String LOG_FILE_SUFFIX = ".log";

    private static Context appContext;
    private static LogEntry.Level minLevel = LogEntry.Level.DEBUG;
    private static final List<LogEntry> inMemoryEntries =
            Collections.synchronizedList(new ArrayList<LogEntry>());

    private static final BlockingQueue<LogEntry> writeQueue = new LinkedBlockingQueue<>();
    private static final AtomicBoolean writerRunning = new AtomicBoolean(false);
    private static Thread writerThread;

    private Logger() {
        // Utility
    }

    /**
     * Must be called once from Application.onCreate().
     */
    public static synchronized void init(Context context) {
        if (appContext != null) {
            return;
        }
        appContext = context.getApplicationContext();

        // Restore effective log level and prune expired log files.
        minLevel = SettingsManager.getEffectiveLogLevel(appContext);
        cleanupExpiredLogs();

        startWriterThread();
        info(TAG, "Logger initialized. minLevel=" + minLevel.name());
    }

    public static void setMinLevel(LogEntry.Level level) {
        if (level != null) {
            minLevel = level;
            info(TAG, "Log level changed to " + level.name());
        }
    }

    public static LogEntry.Level getMinLevel() {
        return minLevel;
    }

    // -------------------------------------------------------------------------
    // Public logging API
    // -------------------------------------------------------------------------

    public static void debug(String component, String message) {
        log(LogEntry.Level.DEBUG, component, message, null);
    }

    public static void info(String component, String message) {
        log(LogEntry.Level.INFO, component, message, null);
    }

    public static void warn(String component, String message) {
        log(LogEntry.Level.WARN, component, message, null);
    }

    public static void error(String component, String message) {
        log(LogEntry.Level.ERROR, component, message, null);
    }

    public static void error(String component, String message, Throwable t) {
        log(LogEntry.Level.ERROR, component, message, t);
    }

    private static void log(LogEntry.Level level, String component, String message, Throwable t) {
        if (level.ordinal() < minLevel.ordinal()) {
            return;
        }

        String exceptionInfo = null;
        if (t != null) {
            StringWriter sw = new StringWriter();
            t.printStackTrace(new PrintWriter(sw));
            exceptionInfo = sw.toString();
        }

        LogEntry entry = new LogEntry(
                System.currentTimeMillis(),
                level,
                component,
                message,
                exceptionInfo
        );

        // Mirror to Android logcat for development convenience
        switch (level) {
            case DEBUG:
                Log.d(component, message, t);
                break;
            case INFO:
                Log.i(component, message, t);
                break;
            case WARN:
                Log.w(component, message, t);
                break;
            case ERROR:
                Log.e(component, message, t);
                break;
        }

        // In-memory ring buffer
        synchronized (inMemoryEntries) {
            inMemoryEntries.add(entry);
            while (inMemoryEntries.size() > MAX_IN_MEMORY_ENTRIES) {
                inMemoryEntries.remove(0);
            }
        }

        // File logging is an explicit user setting; in-memory diagnostics remain available.
        if (appContext != null && SettingsManager.isLogToFile(appContext)
                && !writeQueue.offer(entry)) {
            Log.e(TAG, "Failed to enqueue log entry");
        }
    }

    /**
     * Returns a snapshot of recent in-memory log entries (newest last).
     */
    public static List<LogEntry> getRecentEntries() {
        synchronized (inMemoryEntries) {
            return new ArrayList<>(inMemoryEntries);
        }
    }

    /**
     * Clears in-memory buffer and rotates/deletes log files.
     */
    public static void clearLogs() {
        synchronized (inMemoryEntries) {
            inMemoryEntries.clear();
        }
        writeQueue.clear();

        if (appContext == null) {
            return;
        }

        File logDir = getLogDirectory();
        if (logDir == null || !logDir.exists()) {
            return;
        }

        File[] files = logDir.listFiles();
        if (files != null) {
            for (File f : files) {
                if (f.getName().startsWith(LOG_FILE_PREFIX) && f.getName().endsWith(LOG_FILE_SUFFIX)) {
                    //noinspection ResultOfMethodCallIgnored
                    f.delete();
                }
            }
        }
        info(TAG, "Logs cleared by user request");
    }

    public static File getLogDirectory() {
        if (appContext == null) {
            return null;
        }
        File dir = new File(appContext.getFilesDir(), "logs");
        if (!dir.exists()) {
            //noinspection ResultOfMethodCallIgnored
            dir.mkdirs();
        }
        return dir;
    }

    private static File getCurrentLogFile() {
        File dir = getLogDirectory();
        if (dir == null) {
            return null;
        }

        File[] files = dir.listFiles((d, name) ->
                name.startsWith(LOG_FILE_PREFIX) && name.endsWith(LOG_FILE_SUFFIX));

        File current = null;
        if (files != null && files.length > 0) {
            java.util.Arrays.sort(files, (a, b) -> Long.compare(b.lastModified(), a.lastModified()));
            if (files[0].length() < MAX_LOG_FILE_BYTES) {
                current = files[0];
            }
        }

        if (current == null) {
            String name = LOG_FILE_PREFIX + System.currentTimeMillis() + LOG_FILE_SUFFIX;
            current = new File(dir, name);
        }

        if (files != null && files.length > MAX_LOG_FILES) {
            for (int i = MAX_LOG_FILES; i < files.length; i++) {
                //noinspection ResultOfMethodCallIgnored
                files[i].delete();
            }
        }

        return current;
    }

    private static void cleanupExpiredLogs() {
        File dir = getLogDirectory();
        if (dir == null || !dir.isDirectory()) return;
        long retentionDays = SettingsManager.getLogRetentionDays(appContext);
        long cutoff = System.currentTimeMillis()
                - retentionDays * 24L * 60L * 60L * 1000L;
        File[] files = dir.listFiles((d, name) ->
                name.startsWith(LOG_FILE_PREFIX) && name.endsWith(LOG_FILE_SUFFIX));
        if (files == null) return;
        for (File file : files) {
            if (file.lastModified() < cutoff) {
                //noinspection ResultOfMethodCallIgnored
                file.delete();
            }
        }
    }

    private static void startWriterThread() {
        if (writerRunning.getAndSet(true)) {
            return;
        }
        writerThread = new Thread(() -> {
            while (writerRunning.get()) {
                try {
                    LogEntry entry = writeQueue.take();
                    writeEntryToFile(entry);
                } catch (InterruptedException e) {
                    Thread.currentThread().interrupt();
                    break;
                } catch (Exception e) {
                    Log.e(TAG, "Writer thread error", e);
                }
            }
        }, "SsMeta-LogWriter");
        writerThread.setDaemon(true);
        writerThread.start();
    }

    private static void writeEntryToFile(LogEntry entry) {
        File file = getCurrentLogFile();
        if (file == null) {
            return;
        }
        try (BufferedWriter writer = new BufferedWriter(new FileWriter(file, true))) {
            writer.write(entry.format());
            writer.newLine();
            writer.flush();
        } catch (IOException e) {
            Log.e(TAG, "Failed to write log entry to file", e);
        }
    }
}
