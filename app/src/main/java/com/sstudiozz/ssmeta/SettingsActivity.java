package com.sstudiozz.ssmeta;

import android.os.Bundle;
import android.view.MenuItem;
import android.widget.ArrayAdapter;
import android.widget.Spinner;
import android.widget.TextView;

import androidx.annotation.NonNull;
import androidx.appcompat.app.AppCompatActivity;
import androidx.appcompat.app.AppCompatDelegate;
import androidx.appcompat.widget.Toolbar;

/**
 * Functional settings screen.
 * Theme, log level, version info, native library version, license notice.
 * All settings persist via SettingsManager / SharedPreferences.
 */
public class SettingsActivity extends AppCompatActivity {

    private static final String TAG = "SettingsActivity";

    private Spinner spinnerTheme;
    private Spinner spinnerLogLevel;
    private TextView textAppVersion;
    private TextView textNativeVersion;
    private TextView textLicense;

    private boolean suppressSpinnerCallbacks = false;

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

        spinnerTheme = findViewById(R.id.spinner_theme);
        spinnerLogLevel = findViewById(R.id.spinner_log_level);
        textAppVersion = findViewById(R.id.text_app_version);
        textNativeVersion = findViewById(R.id.text_native_version);
        textLicense = findViewById(R.id.text_license);

        setupThemeSpinner();
        setupLogLevelSpinner();
        populateVersionInfo();

        textLicense.setText(R.string.license_summary);

        Logger.info(TAG, "SettingsActivity opened");
    }

    private void setupThemeSpinner() {
        String[] themes = {
                getString(R.string.theme_system),
                getString(R.string.theme_dark),
                getString(R.string.theme_light)
        };
        ArrayAdapter<String> adapter = new ArrayAdapter<>(
                this, android.R.layout.simple_spinner_item, themes);
        adapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        spinnerTheme.setAdapter(adapter);

        String current = SettingsManager.getTheme(this);
        int pos = 0;
        if (SettingsManager.THEME_DARK.equals(current)) {
            pos = 1;
        } else if (SettingsManager.THEME_LIGHT.equals(current)) {
            pos = 2;
        }
        suppressSpinnerCallbacks = true;
        spinnerTheme.setSelection(pos);
        suppressSpinnerCallbacks = false;

        spinnerTheme.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener() {
            @Override
            public void onItemSelected(android.widget.AdapterView<?> parent, android.view.View view, int position, long id) {
                if (suppressSpinnerCallbacks) {
                    return;
                }
                String theme;
                switch (position) {
                    case 1:
                        theme = SettingsManager.THEME_DARK;
                        AppCompatDelegate.setDefaultNightMode(AppCompatDelegate.MODE_NIGHT_YES);
                        break;
                    case 2:
                        theme = SettingsManager.THEME_LIGHT;
                        AppCompatDelegate.setDefaultNightMode(AppCompatDelegate.MODE_NIGHT_NO);
                        break;
                    default:
                        theme = SettingsManager.THEME_SYSTEM;
                        AppCompatDelegate.setDefaultNightMode(AppCompatDelegate.MODE_NIGHT_FOLLOW_SYSTEM);
                        break;
                }
                SettingsManager.setTheme(SettingsActivity.this, theme);
            }

            @Override
            public void onNothingSelected(android.widget.AdapterView<?> parent) {
            }
        });
    }

    private void setupLogLevelSpinner() {
        String[] levels = {
                LogEntry.Level.DEBUG.name(),
                LogEntry.Level.INFO.name(),
                LogEntry.Level.WARN.name(),
                LogEntry.Level.ERROR.name()
        };
        ArrayAdapter<String> adapter = new ArrayAdapter<>(
                this, android.R.layout.simple_spinner_item, levels);
        adapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        spinnerLogLevel.setAdapter(adapter);

        String current = SettingsManager.getLogLevel(this);
        int pos = 0;
        for (int i = 0; i < levels.length; i++) {
            if (levels[i].equals(current)) {
                pos = i;
                break;
            }
        }
        suppressSpinnerCallbacks = true;
        spinnerLogLevel.setSelection(pos);
        suppressSpinnerCallbacks = false;

        spinnerLogLevel.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener() {
            @Override
            public void onItemSelected(android.widget.AdapterView<?> parent, android.view.View view, int position, long id) {
                if (suppressSpinnerCallbacks) {
                    return;
                }
                String level = levels[position];
                SettingsManager.setLogLevel(SettingsActivity.this, level);
            }

            @Override
            public void onNothingSelected(android.widget.AdapterView<?> parent) {
            }
        });
    }

    private void populateVersionInfo() {
        String appVer = BuildConfig.VERSION_NAME + " (" + BuildConfig.VERSION_CODE + ")";
        textAppVersion.setText(getString(R.string.app_version_fmt, appVer));

        String nativeVer;
        if (NativeBridge.isLibraryLoaded()) {
            nativeVer = NativeBridge.getNativeVersion();
        } else {
            nativeVer = getString(R.string.native_not_loaded);
        }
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
