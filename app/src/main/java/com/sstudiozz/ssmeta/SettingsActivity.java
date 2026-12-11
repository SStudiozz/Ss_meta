package com.sstudiozz.ssmeta;

import android.os.Bundle;
import android.view.MenuItem;
import android.widget.ArrayAdapter;
import android.widget.CompoundButton;
import android.widget.Spinner;
import android.widget.TextView;

import androidx.annotation.NonNull;
import androidx.appcompat.app.AppCompatActivity;
import androidx.appcompat.widget.SwitchCompat;
import androidx.appcompat.widget.Toolbar;

/** Full settings. Appearance removed. Logging, Diagnostics, Library, Runtime, Privacy, About. */
public class SettingsActivity extends AppCompatActivity {

    private static final String TAG = "SettingsActivity";

    private Spinner spinnerLogLevel;
    private Spinner spinnerRetention;
    private Spinner spinnerDeviceProfile;
    private final String[] deviceProfileIds = {"quest2", "quest_pro", "quest3", "quest3s"};
    private final String[] deviceProfileLabels = {"Meta Quest 2", "Meta Quest Pro", "Meta Quest 3", "Meta Quest 3S"};
    private SwitchCompat switchLogToFile;
    private SwitchCompat switchVerboseDiag;
    private SwitchCompat switchShowNative;
    private SwitchCompat switchConfirmImport;
    private SwitchCompat switchAutoScan;
    private SwitchCompat switchKeepScreenOn;
    private SwitchCompat switchPreferArm64;
    private SwitchCompat switchAnalytics;
    private SwitchCompat switchCrashReports;
    private TextView textAppVersion;
    private TextView textNativeVersion;
    private TextView textDeviceIdentity;

    private boolean suppressCallbacks = false;

    private final String[] logLevels = {
            LogEntry.Level.DEBUG.name(),
            LogEntry.Level.INFO.name(),
            LogEntry.Level.WARN.name(),
            LogEntry.Level.ERROR.name()
    };

    private final int[] retentionDays = {1, 3, 7, 14, 30};

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_settings);

        Toolbar toolbar = findViewById(R.id.toolbar);
        setSupportActionBar(toolbar);
        if (getSupportActionBar() != null) {
            getSupportActionBar().setDisplayHomeAsUpEnabled(true);
            getSupportActionBar().setTitle(R.string.settings_title);
        }

        bindViews();
        suppressCallbacks = true;
        loadFromPrefs();
        suppressCallbacks = false;
        wireListeners();
        populateAbout();

        Logger.info(TAG, "SettingsActivity opened");
    }

    private void bindViews() {
        spinnerLogLevel = findViewById(R.id.spinner_log_level);
        spinnerRetention = findViewById(R.id.spinner_log_retention);
        spinnerDeviceProfile = findViewById(R.id.spinner_device_profile);
        switchLogToFile = findViewById(R.id.switch_log_to_file);
        switchVerboseDiag = findViewById(R.id.switch_verbose_diagnostics);
        switchShowNative = findViewById(R.id.switch_show_native_status);
        switchConfirmImport = findViewById(R.id.switch_confirm_import);
        switchAutoScan = findViewById(R.id.switch_auto_scan);
        switchKeepScreenOn = findViewById(R.id.switch_keep_screen_on);
        switchPreferArm64 = findViewById(R.id.switch_prefer_arm64);
        switchAnalytics = findViewById(R.id.switch_analytics);
        switchCrashReports = findViewById(R.id.switch_crash_reports);
        textAppVersion = findViewById(R.id.text_app_version);
        textNativeVersion = findViewById(R.id.text_native_version);
        textDeviceIdentity = findViewById(R.id.text_device_identity);

        ArrayAdapter<String> levelAdapter = new ArrayAdapter<>(
                this, android.R.layout.simple_spinner_item, logLevels);
        levelAdapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        spinnerLogLevel.setAdapter(levelAdapter);

        String[] retentionLabels = new String[retentionDays.length];
        for (int i = 0; i < retentionDays.length; i++) {
            retentionLabels[i] = getString(R.string.retention_days_fmt, retentionDays[i]);
        }
        ArrayAdapter<String> retentionAdapter = new ArrayAdapter<>(
                this, android.R.layout.simple_spinner_item, retentionLabels);
        retentionAdapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        spinnerRetention.setAdapter(retentionAdapter);

        ArrayAdapter<String> profileAdapter = new ArrayAdapter<>(
                this, android.R.layout.simple_spinner_item, deviceProfileLabels);
        profileAdapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        spinnerDeviceProfile.setAdapter(profileAdapter);
    }

    private void loadFromPrefs() {
        String level = SettingsManager.getLogLevel(this);
        int levelPos = 1;
        for (int i = 0; i < logLevels.length; i++) {
            if (logLevels[i].equals(level)) {
                levelPos = i;
                break;
            }
        }
        spinnerLogLevel.setSelection(levelPos);

        int days = SettingsManager.getLogRetentionDays(this);
        int retPos = 2;
        for (int i = 0; i < retentionDays.length; i++) {
            if (retentionDays[i] == days) {
                retPos = i;
                break;
            }
        }
        spinnerRetention.setSelection(retPos);

        String profileId = SettingsManager.getDeviceProfile(this);
        int profilePos = 0;
        for (int i = 0; i < deviceProfileIds.length; i++) {
            if (deviceProfileIds[i].equals(profileId)) { profilePos = i; break; }
        }
        spinnerDeviceProfile.setSelection(profilePos);
        if (NativeBridge.isLibraryLoaded()) NativeBridge.setDeviceProfile(deviceProfileIds[profilePos]);
        refreshDeviceIdentity();

        switchLogToFile.setChecked(SettingsManager.isLogToFile(this));
        switchVerboseDiag.setChecked(SettingsManager.isVerboseDiagnostics(this));
        switchShowNative.setChecked(SettingsManager.isShowNativeStatus(this));
        switchConfirmImport.setChecked(SettingsManager.isConfirmImport(this));
        switchAutoScan.setChecked(SettingsManager.isAutoScanLibrary(this));
        switchKeepScreenOn.setChecked(SettingsManager.isKeepScreenOn(this));
        switchPreferArm64.setChecked(SettingsManager.isPreferArm64(this));
        switchAnalytics.setChecked(false);
        switchCrashReports.setChecked(false);
        switchAnalytics.setEnabled(false);
        switchCrashReports.setEnabled(false);
    }

    private void wireListeners() {
        spinnerLogLevel.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener() {
            @Override
            public void onItemSelected(android.widget.AdapterView<?> parent, android.view.View view, int position, long id) {
                if (suppressCallbacks) return;
                SettingsManager.setLogLevel(SettingsActivity.this, logLevels[position]);
            }
            @Override
            public void onNothingSelected(android.widget.AdapterView<?> parent) {}
        });

        spinnerDeviceProfile.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener() {
            @Override
            public void onItemSelected(android.widget.AdapterView<?> parent, android.view.View view, int position, long id) {
                if (suppressCallbacks) return;
                SettingsManager.setDeviceProfile(SettingsActivity.this, deviceProfileIds[position]);
                refreshDeviceIdentity();
            }
            @Override
            public void onNothingSelected(android.widget.AdapterView<?> parent) {}
        });

        spinnerRetention.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener() {
            @Override
            public void onItemSelected(android.widget.AdapterView<?> parent, android.view.View view, int position, long id) {
                if (suppressCallbacks) return;
                SettingsManager.setLogRetentionDays(SettingsActivity.this, retentionDays[position]);
            }
            @Override
            public void onNothingSelected(android.widget.AdapterView<?> parent) {}
        });

        CompoundButton.OnCheckedChangeListener listener = (button, checked) -> {
            if (suppressCallbacks) return;
            int id = button.getId();
            if (id == R.id.switch_log_to_file) {
                SettingsManager.setLogToFile(this, checked);
            } else if (id == R.id.switch_verbose_diagnostics) {
                SettingsManager.setVerboseDiagnostics(this, checked);
            } else if (id == R.id.switch_show_native_status) {
                SettingsManager.setShowNativeStatus(this, checked);
            } else if (id == R.id.switch_confirm_import) {
                SettingsManager.setConfirmImport(this, checked);
            } else if (id == R.id.switch_auto_scan) {
                SettingsManager.setAutoScanLibrary(this, checked);
            } else if (id == R.id.switch_keep_screen_on) {
                SettingsManager.setKeepScreenOn(this, checked);
            } else if (id == R.id.switch_prefer_arm64) {
                SettingsManager.setPreferArm64(this, checked);
            }
        };

        switchLogToFile.setOnCheckedChangeListener(listener);
        switchVerboseDiag.setOnCheckedChangeListener(listener);
        switchShowNative.setOnCheckedChangeListener(listener);
        switchConfirmImport.setOnCheckedChangeListener(listener);
        switchAutoScan.setOnCheckedChangeListener(listener);
        switchKeepScreenOn.setOnCheckedChangeListener(listener);
        switchPreferArm64.setOnCheckedChangeListener(listener);
    }

    private void refreshDeviceIdentity() {
        String identity = NativeBridge.getDeviceIdentity();
        textDeviceIdentity.setText(identity);
    }

    private void populateAbout() {
        String appVer = BuildConfig.VERSION_NAME + " (" + BuildConfig.VERSION_CODE + ")";
        textAppVersion.setText(getString(R.string.app_version_fmt, appVer));
        String nativeVer = NativeBridge.isLibraryLoaded()
                ? NativeBridge.getNativeVersion()
                : getString(R.string.native_not_loaded);
        textNativeVersion.setText(getString(R.string.native_version_fmt, nativeVer));
    }

    @Override
    public boolean onOptionsItemSelected(@NonNull MenuItem item) {
        if (item.getItemId() == android.R.id.home) {
            finish();
            return true;
        }
        return super.onOptionsItemSelected(item);
    }
}
