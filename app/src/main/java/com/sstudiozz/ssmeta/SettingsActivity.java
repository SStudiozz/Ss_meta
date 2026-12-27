package com.sstudiozz.ssmeta;

import android.os.Bundle;
import android.view.MenuItem;
import android.widget.ArrayAdapter;
import android.widget.CompoundButton;
import android.widget.Spinner;
import android.widget.SeekBar;
import android.widget.TextView;

import androidx.annotation.NonNull;
import androidx.appcompat.app.AppCompatActivity;
import androidx.appcompat.widget.SwitchCompat;
import androidx.appcompat.widget.Toolbar;

/** Settings for the implemented local library, diagnostics, and VTA input features. */
public class SettingsActivity extends AppCompatActivity {

    private static final String TAG = "SettingsActivity";

    private Spinner spinnerLogLevel;
    private Spinner spinnerRetention;
    private Spinner spinnerDeviceProfile;
    private Spinner spinnerDisplayMode;
    private SeekBar seekRenderScale;
    private TextView textRenderScale;
    private final String[] deviceProfileIds = {"quest2", "quest_pro", "quest3", "quest3s"};
    private final String[] deviceProfileLabels = {
            "Meta Quest 2", "Meta Quest Pro", "Meta Quest 3", "Meta Quest 3S"
    };
    private final String[] displayModeIds = {"mono", "stereo"};
    private final String[] displayModeLabels = {"Single screen (mono)", "Dual screen (stereo SBS)"};
    private SwitchCompat switchLogToFile;
    private SwitchCompat switchVerboseDiag;
    private SwitchCompat switchShowNative;
    private SwitchCompat switchConfirmImport;
    private SwitchCompat switchMotionInput;
    private SwitchCompat switchKeepScreenOn;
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
        applyKeepScreenOn();

        Logger.info(TAG, "SettingsActivity opened");
    }

    @Override
    protected void onResume() {
        super.onResume();
        applyKeepScreenOn();
    }

    @Override
    protected void onPause() {
        getWindow().clearFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        super.onPause();
    }

    private void applyKeepScreenOn() {
        if (SettingsManager.isKeepScreenOn(this)) {
            getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        } else {
            getWindow().clearFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        }
    }

    private void bindViews() {
        spinnerLogLevel = findViewById(R.id.spinner_log_level);
        spinnerRetention = findViewById(R.id.spinner_log_retention);
        spinnerDeviceProfile = findViewById(R.id.spinner_device_profile);
        spinnerDisplayMode = findViewById(R.id.spinner_display_mode);
        seekRenderScale = findViewById(R.id.seek_render_scale);
        textRenderScale = findViewById(R.id.text_render_scale);
        switchLogToFile = findViewById(R.id.switch_log_to_file);
        switchVerboseDiag = findViewById(R.id.switch_verbose_diagnostics);
        switchShowNative = findViewById(R.id.switch_show_native_status);
        switchConfirmImport = findViewById(R.id.switch_confirm_import);
        switchMotionInput = findViewById(R.id.switch_motion_input);
        switchKeepScreenOn = findViewById(R.id.switch_keep_screen_on);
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

        ArrayAdapter<String> displayModeAdapter = new ArrayAdapter<>(
                this, android.R.layout.simple_spinner_item, displayModeLabels);
        displayModeAdapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        spinnerDisplayMode.setAdapter(displayModeAdapter);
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
            if (deviceProfileIds[i].equals(profileId)) {
                profilePos = i;
                break;
            }
        }
        spinnerDeviceProfile.setSelection(profilePos);
        if (NativeBridge.isLibraryLoaded()) {
            NativeBridge.setDeviceProfile(deviceProfileIds[profilePos]);
        }
        refreshDeviceIdentity();

        String displayMode = SettingsManager.getDisplayMode(this);
        spinnerDisplayMode.setSelection("stereo".equals(displayMode) ? 1 : 0);
        int renderScale = SettingsManager.getRenderScalePercent(this);
        seekRenderScale.setProgress(renderScale - 25);
        textRenderScale.setText(getString(R.string.render_scale_value, renderScale));

        switchLogToFile.setChecked(SettingsManager.isLogToFile(this));
        switchVerboseDiag.setChecked(SettingsManager.isVerboseDiagnostics(this));
        switchShowNative.setChecked(SettingsManager.isShowNativeStatus(this));
        switchConfirmImport.setChecked(SettingsManager.isConfirmImport(this));
        switchMotionInput.setChecked(SettingsManager.isMotionInputEnabled(this));
        switchKeepScreenOn.setChecked(SettingsManager.isKeepScreenOn(this));
    }

    private void wireListeners() {
        spinnerLogLevel.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener() {
            @Override
            public void onItemSelected(android.widget.AdapterView<?> parent,
                                       android.view.View view, int position, long id) {
                if (!suppressCallbacks) {
                    SettingsManager.setLogLevel(SettingsActivity.this, logLevels[position]);
                }
            }
            @Override
            public void onNothingSelected(android.widget.AdapterView<?> parent) {}
        });

        spinnerDeviceProfile.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener() {
            @Override
            public void onItemSelected(android.widget.AdapterView<?> parent,
                                       android.view.View view, int position, long id) {
                if (suppressCallbacks) return;
                SettingsManager.setDeviceProfile(SettingsActivity.this, deviceProfileIds[position]);
                refreshDeviceIdentity();
            }
            @Override
            public void onNothingSelected(android.widget.AdapterView<?> parent) {}
        });

        spinnerDisplayMode.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener() {
            @Override
            public void onItemSelected(android.widget.AdapterView<?> parent,
                                       android.view.View view, int position, long id) {
                if (!suppressCallbacks) {
                    SettingsManager.setDisplayMode(SettingsActivity.this, displayModeIds[position]);
                }
            }
            @Override
            public void onNothingSelected(android.widget.AdapterView<?> parent) {}
        });

        seekRenderScale.setMax(75);
        seekRenderScale.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override
            public void onProgressChanged(SeekBar seekBar, int progress, boolean fromUser) {
                int percent = progress + 25;
                textRenderScale.setText(getString(R.string.render_scale_value, percent));
                if (fromUser) SettingsManager.setRenderScalePercent(SettingsActivity.this, percent);
            }
            @Override public void onStartTrackingTouch(SeekBar seekBar) {}
            @Override public void onStopTrackingTouch(SeekBar seekBar) {}
        });

        spinnerRetention.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener() {
            @Override
            public void onItemSelected(android.widget.AdapterView<?> parent,
                                       android.view.View view, int position, long id) {
                if (!suppressCallbacks) {
                    SettingsManager.setLogRetentionDays(SettingsActivity.this, retentionDays[position]);
                }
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
            } else if (id == R.id.switch_motion_input) {
                SettingsManager.setMotionInputEnabled(this, checked);
            } else if (id == R.id.switch_keep_screen_on) {
                SettingsManager.setKeepScreenOn(this, checked);
                applyKeepScreenOn();
            }
        };

        switchLogToFile.setOnCheckedChangeListener(listener);
        switchVerboseDiag.setOnCheckedChangeListener(listener);
        switchShowNative.setOnCheckedChangeListener(listener);
        switchConfirmImport.setOnCheckedChangeListener(listener);
        switchMotionInput.setOnCheckedChangeListener(listener);
        switchKeepScreenOn.setOnCheckedChangeListener(listener);
    }

    private void refreshDeviceIdentity() {
        textDeviceIdentity.setText(NativeBridge.getDeviceIdentity());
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
