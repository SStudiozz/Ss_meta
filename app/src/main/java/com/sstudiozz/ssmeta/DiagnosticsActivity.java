package com.sstudiozz.ssmeta;

import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.view.MenuItem;
import android.widget.Button;
import android.widget.TextView;
import android.widget.Toast;

import androidx.annotation.NonNull;
import androidx.appcompat.app.AlertDialog;
import androidx.appcompat.app.AppCompatActivity;
import androidx.appcompat.widget.Toolbar;
import androidx.core.content.FileProvider;
import androidx.recyclerview.widget.LinearLayoutManager;
import androidx.recyclerview.widget.RecyclerView;

import java.io.File;
import java.util.List;

/**
 * Diagnostics screen: readable log list, clear logs (with confirmation),
 * and export via Android share/file picker APIs.
 */
public class DiagnosticsActivity extends AppCompatActivity {

    private static final String TAG = "DiagnosticsActivity";

    private RecyclerView logList;
    private TextView emptyLogs;
    private LogAdapter adapter;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_diagnostics);

        Toolbar toolbar = findViewById(R.id.toolbar);
        setSupportActionBar(toolbar);
        if (getSupportActionBar() != null) {
            getSupportActionBar().setDisplayHomeAsUpEnabled(true);
            getSupportActionBar().setTitle(R.string.diagnostics_title);
        }

        logList = findViewById(R.id.log_list);
        emptyLogs = findViewById(R.id.empty_logs);
        Button btnClear = findViewById(R.id.btn_clear_logs);
        Button btnExport = findViewById(R.id.btn_export_logs);
        Button btnRefresh = findViewById(R.id.btn_refresh);

        adapter = new LogAdapter();
        logList.setLayoutManager(new LinearLayoutManager(this));
        logList.setAdapter(adapter);

        btnClear.setOnClickListener(v -> confirmClearLogs());
        btnExport.setOnClickListener(v -> exportLogs());
        btnRefresh.setOnClickListener(v -> refreshLogs());

        refreshLogs();
        Logger.info(TAG, "DiagnosticsActivity opened");
    }

    private void refreshLogs() {
        List<LogEntry> entries = Logger.getRecentEntries();
        adapter.setEntries(entries);

        if (entries.isEmpty()) {
            emptyLogs.setVisibility(android.view.View.VISIBLE);
            logList.setVisibility(android.view.View.GONE);
        } else {
            emptyLogs.setVisibility(android.view.View.GONE);
            logList.setVisibility(android.view.View.VISIBLE);
            logList.scrollToPosition(entries.size() - 1);
        }
    }

    private void confirmClearLogs() {
        new AlertDialog.Builder(this)
                .setTitle(R.string.clear_logs_title)
                .setMessage(R.string.clear_logs_message)
                .setPositiveButton(R.string.clear, (d, w) -> {
                    Logger.clearLogs();
                    refreshLogs();
                    Toast.makeText(this, R.string.logs_cleared, Toast.LENGTH_SHORT).show();
                })
                .setNegativeButton(android.R.string.cancel, null)
                .show();
    }

    private void exportLogs() {
        File logDir = Logger.getLogDirectory();
        if (logDir == null || !logDir.exists()) {
            Toast.makeText(this, R.string.no_logs_to_export, Toast.LENGTH_SHORT).show();
            return;
        }

        File[] files = logDir.listFiles((d, name) ->
                name.startsWith("ssmeta_") && name.endsWith(".log"));
        if (files == null || files.length == 0) {
            exportInMemoryAsText();
            return;
        }

        java.util.Arrays.sort(files, (a, b) -> Long.compare(b.lastModified(), a.lastModified()));
        File newest = files[0];

        try {
            Uri uri = FileProvider.getUriForFile(
                    this,
                    getPackageName() + ".fileprovider",
                    newest
            );
            Intent share = new Intent(Intent.ACTION_SEND);
            share.setType("text/plain");
            share.putExtra(Intent.EXTRA_STREAM, uri);
            share.putExtra(Intent.EXTRA_SUBJECT, "SS_META Logs");
            share.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            startActivity(Intent.createChooser(share, getString(R.string.export_logs)));
            Logger.info(TAG, "Exporting log file: " + newest.getName());
        } catch (Exception e) {
            Logger.error(TAG, "Export failed", e);
            Toast.makeText(this, R.string.export_failed, Toast.LENGTH_SHORT).show();
        }
    }

    private void exportInMemoryAsText() {
        List<LogEntry> entries = Logger.getRecentEntries();
        if (entries.isEmpty()) {
            Toast.makeText(this, R.string.no_logs_to_export, Toast.LENGTH_SHORT).show();
            return;
        }
        StringBuilder sb = new StringBuilder();
        for (LogEntry e : entries) {
            sb.append(e.format()).append('\n');
        }
        Intent share = new Intent(Intent.ACTION_SEND);
        share.setType("text/plain");
        share.putExtra(Intent.EXTRA_TEXT, sb.toString());
        share.putExtra(Intent.EXTRA_SUBJECT, "SS_META Logs");
        startActivity(Intent.createChooser(share, getString(R.string.export_logs)));
        Logger.info(TAG, "Exported in-memory logs via share sheet");
    }

    @Override
    public boolean onOptionsItemSelected(@NonNull MenuItem item) {
        if (item.getItemId() == android.R.id.home) {
            finish();
            return true;
        }
        return super.onOptionsItemSelected(item);
    }

    private static class LogAdapter extends RecyclerView.Adapter<LogAdapter.VH> {

        private List<LogEntry> entries = new java.util.ArrayList<>();

        void setEntries(List<LogEntry> newEntries) {
            this.entries = newEntries != null ? newEntries : new java.util.ArrayList<>();
            notifyDataSetChanged();
        }

        @NonNull
        @Override
        public VH onCreateViewHolder(@NonNull android.view.ViewGroup parent, int viewType) {
            TextView tv = new TextView(parent.getContext());
            tv.setTextSize(12f);
            tv.setPadding(16, 8, 16, 8);
            tv.setTypeface(android.graphics.Typeface.MONOSPACE);
            tv.setTextIsSelectable(true);
            return new VH(tv);
        }

        @Override
        public void onBindViewHolder(@NonNull VH holder, int position) {
            LogEntry entry = entries.get(position);
            holder.text.setText(entry.format());

            int colorRes;
            switch (entry.getLevel()) {
                case ERROR:
                    colorRes = R.color.log_error;
                    break;
                case WARN:
                    colorRes = R.color.log_warn;
                    break;
                case DEBUG:
                    colorRes = R.color.log_debug;
                    break;
                default:
                    colorRes = R.color.log_info;
                    break;
            }
            holder.text.setTextColor(holder.itemView.getContext()
                    .getResources().getColor(colorRes, holder.itemView.getContext().getTheme()));
        }

        @Override
        public int getItemCount() {
            return entries.size();
        }

        static class VH extends RecyclerView.ViewHolder {
            final TextView text;
            VH(TextView v) {
                super(v);
                text = v;
            }
        }
    }
}
