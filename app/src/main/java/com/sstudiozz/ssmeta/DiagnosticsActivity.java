package com.sstudiozz.ssmeta;

import android.Manifest;
import android.bluetooth.BluetoothAdapter;
import android.bluetooth.BluetoothManager;
import android.bluetooth.le.BluetoothLeScanner;
import android.bluetooth.le.ScanCallback;
import android.bluetooth.le.ScanRecord;
import android.bluetooth.le.ScanResult;
import android.bluetooth.le.ScanSettings;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.ParcelUuid;
import android.provider.Settings;
import android.location.LocationManager;
import android.view.MenuItem;
import android.widget.Button;
import android.widget.TextView;
import android.widget.Toast;

import androidx.activity.result.ActivityResultLauncher;
import androidx.activity.result.contract.ActivityResultContracts;
import androidx.annotation.NonNull;
import androidx.appcompat.app.AlertDialog;
import androidx.appcompat.app.AppCompatActivity;
import androidx.appcompat.widget.Toolbar;
import androidx.core.content.ContextCompat;
import androidx.core.content.FileProvider;
import androidx.recyclerview.widget.LinearLayoutManager;
import androidx.recyclerview.widget.RecyclerView;

import java.io.File;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/**
 * Diagnostics screen: log tools, local Quest reference profile, and a short
 * passive BLE scan. The scan never advertises or pairs as a Quest device.
 */
public class DiagnosticsActivity extends AppCompatActivity {

    private static final String TAG = "DiagnosticsActivity";
    private static final long BLE_SCAN_DURATION_MS = 12000L;
    private static final int BLE_RESULT_LIMIT = 8;

    private RecyclerView logList;
    private TextView emptyLogs;
    private LogAdapter adapter;

    private TextView bleStatus;
    private TextView bleResultsText;
    private Button btnBleScan;
    private ActivityResultLauncher<String[]> blePermissionLauncher;

    private final Handler bleHandler = new Handler(Looper.getMainLooper());
    private final Map<String, BleObservation> bleResults = new LinkedHashMap<>();
    private BluetoothLeScanner bleScanner;
    private ScanCallback bleScanCallback;
    private Runnable bleStopRunnable;
    private boolean bleScanning;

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
        bleStatus = findViewById(R.id.ble_status);
        bleResultsText = findViewById(R.id.ble_results);
        btnBleScan = findViewById(R.id.btn_scan_ble);
        TextView questProfile = findViewById(R.id.quest_profile_status);

        questProfile.setText(getString(
                R.string.quest_profile_current,
                getSelectedProfileName()
        ));
        bleStatus.setText(R.string.ble_ready);
        bleResultsText.setText(R.string.ble_no_results);

        blePermissionLauncher = registerForActivityResult(
                new ActivityResultContracts.RequestMultiplePermissions(),
                result -> {
                    if (hasBlePermissions()) {
                        startBleScan();
                    } else {
                        setBleStatus(getString(R.string.ble_permission_denied));
                        Logger.warn(TAG, "BLE scan permission was denied");
                    }
                }
        );

        adapter = new LogAdapter();
        logList.setLayoutManager(new LinearLayoutManager(this));
        logList.setAdapter(adapter);

        btnClear.setOnClickListener(v -> confirmClearLogs());
        btnExport.setOnClickListener(v -> exportLogs());
        btnRefresh.setOnClickListener(v -> refreshLogs());
        btnBleScan.setOnClickListener(v -> requestPermissionsAndScan());

        refreshLogs();
        Logger.info(TAG, "DiagnosticsActivity opened");
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (SettingsManager.isKeepScreenOn(this)) {
            getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        } else {
            getWindow().clearFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        }
    }

    @Override
    protected void onPause() {
        getWindow().clearFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        super.onPause();
    }

    private String getSelectedProfileName() {
        String profile = SettingsManager.getDeviceProfile(this);
        if ("quest3".equals(profile)) return "Meta Quest 3";
        if ("quest2".equals(profile)) return "Meta Quest 2";
        if ("quest_pro".equals(profile)) return "Meta Quest Pro";
        if ("quest3s".equals(profile)) return "Meta Quest 3S";
        return "Unknown profile";
    }

    private String[] getRequiredBlePermissions() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            return new String[]{
                    Manifest.permission.BLUETOOTH_SCAN,
                    Manifest.permission.BLUETOOTH_CONNECT
            };
        }
        // Android 6–11 require location permission for BLE discovery.
        return new String[]{Manifest.permission.ACCESS_FINE_LOCATION};
    }

    private boolean hasBlePermissions() {
        for (String permission : getRequiredBlePermissions()) {
            if (ContextCompat.checkSelfPermission(this, permission)
                    != PackageManager.PERMISSION_GRANTED) {
                return false;
            }
        }
        return true;
    }

    private void requestPermissionsAndScan() {
        if (!hasBlePermissions()) {
            blePermissionLauncher.launch(getRequiredBlePermissions());
            return;
        }
        startBleScan();
    }

    private boolean isLegacyLocationEnabled() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            LocationManager locationManager =
                    (LocationManager) getSystemService(LOCATION_SERVICE);
            return locationManager != null && locationManager.isLocationEnabled();
        }
        int mode = Settings.Secure.getInt(
                getContentResolver(),
                Settings.Secure.LOCATION_MODE,
                Settings.Secure.LOCATION_MODE_OFF
        );
        return mode != Settings.Secure.LOCATION_MODE_OFF;
    }

    private void startBleScan() {
        stopBleScan(false);

        if (!getPackageManager().hasSystemFeature(PackageManager.FEATURE_BLUETOOTH_LE)) {
            setBleStatus(getString(R.string.ble_not_supported));
            bleResultsText.setText(R.string.ble_no_results);
            return;
        }
        if (Build.VERSION.SDK_INT <= Build.VERSION_CODES.R && !isLegacyLocationEnabled()) {
            setBleStatus(getString(R.string.ble_location_disabled));
            return;
        }

        BluetoothManager manager =
                (BluetoothManager) getSystemService(BLUETOOTH_SERVICE);
        BluetoothAdapter bluetoothAdapter =
                manager != null ? manager.getAdapter() : BluetoothAdapter.getDefaultAdapter();

        if (bluetoothAdapter == null) {
            setBleStatus(getString(R.string.ble_adapter_missing));
            return;
        }

        try {
            if (!bluetoothAdapter.isEnabled()) {
                setBleStatus(getString(R.string.ble_disabled));
                return;
            }
            bleScanner = bluetoothAdapter.getBluetoothLeScanner();
        } catch (SecurityException e) {
            setBleStatus(getString(R.string.ble_permission_denied));
            Logger.warn(TAG, "BLE adapter access was blocked by Android permissions");
            return;
        }

        if (bleScanner == null) {
            setBleStatus(getString(R.string.ble_scanner_unavailable));
            return;
        }

        bleResults.clear();
        bleResultsText.setText(R.string.ble_scanning_results);
        setBleStatus(getString(R.string.ble_scanning));
        btnBleScan.setEnabled(false);
        bleScanning = true;

        bleScanCallback = new ScanCallback() {
            @Override
            public void onScanResult(int callbackType, ScanResult result) {
                recordBleResult(result);
            }

            @Override
            public void onBatchScanResults(List<ScanResult> results) {
                for (ScanResult result : results) {
                    recordBleResult(result);
                }
            }

            @Override
            public void onScanFailed(int errorCode) {
                bleHandler.post(() -> {
                    stopBleScan(false);
                    setBleStatus(getString(R.string.ble_scan_failed, errorCode));
                    btnBleScan.setEnabled(true);
                    Logger.warn(TAG, "BLE scan failed with code " + errorCode);
                });
            }
        };

        try {
            ScanSettings settings = new ScanSettings.Builder()
                    .setScanMode(ScanSettings.SCAN_MODE_BALANCED)
                    .build();
            bleScanner.startScan(null, settings, bleScanCallback);
            Logger.info(TAG, "Passive BLE scan started for 12 seconds");
            bleStopRunnable = () -> {
                stopBleScan(false);
                setBleStatus(getString(
                        R.string.ble_scan_complete,
                        bleResults.size()
                ));
                renderBleResults();
                btnBleScan.setEnabled(true);
            };
            bleHandler.postDelayed(bleStopRunnable, BLE_SCAN_DURATION_MS);
        } catch (SecurityException e) {
            bleScanning = false;
            btnBleScan.setEnabled(true);
            setBleStatus(getString(R.string.ble_permission_denied));
            Logger.warn(TAG, "Android denied BLE scan start");
        } catch (IllegalStateException e) {
            bleScanning = false;
            btnBleScan.setEnabled(true);
            setBleStatus(getString(R.string.ble_scanner_unavailable));
            Logger.error(TAG, "BLE scanner entered an invalid state", e);
        }
    }

    private void recordBleResult(ScanResult result) {
        if (result == null || result.getDevice() == null) return;

        final String internalKey;
        try {
            // Used only in memory to de-duplicate results; never displayed or saved.
            internalKey = result.getDevice().getAddress();
        } catch (SecurityException e) {
            return;
        }

        ScanRecord record = result.getScanRecord();
        String name = record != null ? record.getDeviceName() : null;
        List<ParcelUuid> advertisedUuids =
                record != null ? record.getServiceUuids() : null;
        List<String> serviceUuids = new ArrayList<>();
        if (advertisedUuids != null) {
            for (ParcelUuid uuid : advertisedUuids) {
                serviceUuids.add(uuid.toString());
            }
        }

        BleObservation observation = new BleObservation(
                name == null || name.trim().isEmpty()
                        ? getString(R.string.ble_unnamed_device) : name,
                result.getRssi(),
                serviceUuids
        );

        bleHandler.post(() -> {
            if (!bleScanning || isFinishing()) return;
            bleResults.put(internalKey, observation);
            renderBleResults();
        });
    }

    private void renderBleResults() {
        if (bleResults.isEmpty()) {
            bleResultsText.setText(R.string.ble_no_results);
            return;
        }

        StringBuilder output = new StringBuilder();
        int shown = 0;
        for (BleObservation item : new ArrayList<>(bleResults.values())) {
            if (shown >= BLE_RESULT_LIMIT) break;
            if (shown > 0) output.append("\n\n");
            output.append(item.name)
                    .append(" · ")
                    .append(String.format(Locale.US, "%+d dBm", item.rssi));
            output.append("\n");
            if (item.serviceUuids.isEmpty()) {
                output.append(getString(R.string.ble_no_service_uuids));
            } else {
                output.append(getString(R.string.ble_services_label));
                for (int i = 0; i < item.serviceUuids.size(); i++) {
                    if (i > 0) output.append(", ");
                    output.append(item.serviceUuids.get(i));
                }
            }
            shown++;
        }
        if (bleResults.size() > shown) {
            output.append("\n\n")
                    .append(getString(R.string.ble_more_results, bleResults.size() - shown));
        }
        bleResultsText.setText(output.toString());
    }

    private void setBleStatus(String message) {
        bleStatus.setText(message);
    }

    private void stopBleScan(boolean showCompletion) {
        if (bleStopRunnable != null) {
            bleHandler.removeCallbacks(bleStopRunnable);
            bleStopRunnable = null;
        }

        if (bleScanning && bleScanner != null && bleScanCallback != null) {
            try {
                bleScanner.stopScan(bleScanCallback);
            } catch (SecurityException e) {
                Logger.warn(TAG, "BLE scan stop blocked by Android permissions");
            } catch (IllegalStateException e) {
                Logger.debug(TAG, "BLE scanner was already stopped");
            }
        }
        bleScanning = false;
        btnBleScan.setEnabled(true);
        if (showCompletion) {
            setBleStatus(getString(R.string.ble_scan_complete, bleResults.size()));
        }
    }

    @Override
    protected void onStop() {
        stopBleScan(false);
        super.onStop();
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

    private static class BleObservation {
        final String name;
        final int rssi;
        final List<String> serviceUuids;

        BleObservation(String name, int rssi, List<String> serviceUuids) {
            this.name = name;
            this.rssi = rssi;
            this.serviceUuids = serviceUuids;
        }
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
                    .ContextCompat.getColor(holder.itemView.getContext(), colorRes));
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
