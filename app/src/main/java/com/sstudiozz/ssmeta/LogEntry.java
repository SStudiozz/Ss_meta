package com.sstudiozz.ssmeta;

import java.text.SimpleDateFormat;
import java.util.Date;
import java.util.Locale;
import java.util.TimeZone;

/**
 * Immutable representation of a single log entry.
 */
public final class LogEntry {

    public enum Level {
        DEBUG,
        INFO,
        WARN,
        ERROR
    }

    private final long timestampMs;
    private final Level level;
    private final String component;
    private final String message;
    private final String exceptionInfo; // nullable

    public LogEntry(long timestampMs, Level level, String component, String message, String exceptionInfo) {
        this.timestampMs = timestampMs;
        this.level = level != null ? level : Level.INFO;
        this.component = component != null ? component : "Unknown";
        this.message = message != null ? message : "";
        this.exceptionInfo = exceptionInfo;
    }

    public long getTimestampMs() {
        return timestampMs;
    }

    public Level getLevel() {
        return level;
    }

    public String getComponent() {
        return component;
    }

    public String getMessage() {
        return message;
    }

    public String getExceptionInfo() {
        return exceptionInfo;
    }

    /**
     * Formats the entry as a single human-readable line suitable for file storage and UI display.
     */
    public String format() {
        SimpleDateFormat sdf = new SimpleDateFormat("yyyy-MM-dd HH:mm:ss.SSS", Locale.US);
        sdf.setTimeZone(TimeZone.getDefault());
        String time = sdf.format(new Date(timestampMs));

        StringBuilder sb = new StringBuilder();
        sb.append(time)
                .append(" [")
                .append(level.name())
                .append("] [")
                .append(component)
                .append("] ")
                .append(message);

        if (exceptionInfo != null && !exceptionInfo.isEmpty()) {
            sb.append("\n  Exception: ").append(exceptionInfo);
        }
        return sb.toString();
    }

    @Override
    public String toString() {
        return format();
    }
}
