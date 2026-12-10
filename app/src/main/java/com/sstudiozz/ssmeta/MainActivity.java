package com.sstudiozz.ssmeta;

import android.content.Intent;
import android.os.Bundle;
import android.view.Menu;
import android.view.MenuItem;
import android.widget.Button;
import android.widget.TextView;
import android.widget.Toast;

import androidx.annotation.NonNull;
import androidx.appcompat.app.AppCompatActivity;
import androidx.appcompat.app.AppCompatDelegate;
import androidx.appcompat.widget.Toolbar;

/**
 * Main screen of SS_META.
 * Shows branding, empty library state, import button (UI prototype only),
 * and navigation to Settings and Diagnostics.
 * Honest about development status — no claims of working VR compatibility.
 */
public class MainActivity extends AppCompatActivity {

    private static final String TAG = "MainActivity";

    private TextView statusNative;
    private TextView emptyStateTitle;
    private TextView emptyStateSubtitle;
    private Button btnImport;
    private Button btnDiagnostics;
    private Button btnSettings;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        applyThemeFromSettings();
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        Toolbar toolbar = findViewById(R.id.toolbar);
        setSupportActionBar(toolbar);
        if (getSupportActionBar() != null) {
            getSupportActionBar().setTitle(R.string.app_name);
        }

        statusNative = findViewById(R.id.status_native);
        emptyStateTitle = findViewById(R.id.empty_state_title);
        emptyStateSubtitle = findViewById(R.id.empty_state_subtitle);
        btnImport = findViewById(R.id.btn_import);
        btnDiagnostics = findViewById(R.id.btn_diagnostics);
        btnSettings = findViewById(R.id.btn_settings);

        emptyStateTitle.setText(R.string.empty_library_title);
        emptyStateSubtitle.setText(R.string.empty_library_subtitle);

        btnImport.setOnClickListener(v -> onImportClicked());
        btnDiagnostics.setOnClickListener(v ->
                startActivity(new Intent(this, DiagnosticsActivity.class)));
        btnSettings.setOnClickListener(v ->
                startActivity(new Intent(this, SettingsActivity.class)));

        updateNativeStatus();
        Logger.info(TAG, "MainActivity created");
    }

    @Override
    protected void onResume() {
        super.onResume();
        updateNativeStatus();
    }

    private void applyThemeFromSettings() {
        String theme = SettingsManager.getTheme(this);
        switch (theme) {
            case SettingsManager.THEME_DARK:
                AppCompatDelegate.setDefaultNightMode(AppCompatDelegate.MODE_NIGHT_YES);
                break;
            case SettingsManager.THEME_LIGHT:
                AppCompatDelegate.setDefaultNightMode(AppCompatDelegate.MODE_NIGHT_NO);
                break;
            default:
                AppCompatDelegate.setDefaultNightMode(AppCompatDelegate.MODE_NIGHT_FOLLOW_SYSTEM);
                break;
        }
    }

    private void updateNativeStatus() {
        boolean loaded = NativeBridge.isLibraryLoaded();
        String version = NativeBridge.getNativeVersion();
        String status = NativeBridge.getNativeStatus();

        if (loaded) {
            statusNative.setText(getString(R.string.native_status_ok, version, status));
            statusNative.setTextColor(getResources().getColor(R.color.status_ok, getTheme()));
        } else {
            String err = NativeBridge.getLoadError();
            if (err == null) {
                err = "not attempted";
            }
            statusNative.setText(getString(R.string.native_status_fail, err));
            statusNative.setTextColor(getResources().getColor(R.color.status_error, getTheme()));
        }
    }

    private void onImportClicked() {
        Logger.info(TAG, "Import button pressed (prototype – no action taken)");
        Toast.makeText(this, R.string.import_not_implemented, Toast.LENGTH_LONG).show();
    }

    @Override
    public boolean onCreateOptionsMenu(Menu menu) {
        getMenuInflater().inflate(R.menu.menu_main, menu);
        return true;
    }

    @Override
    public boolean onOptionsItemSelected(@NonNull MenuItem item) {
        int id = item.getItemId();
        if (id == R.id.action_diagnostics) {
            startActivity(new Intent(this, DiagnosticsActivity.class));
            return true;
        } else if (id == R.id.action_settings) {
            startActivity(new Intent(this, SettingsActivity.class));
            return true;
        }
        return super.onOptionsItemSelected(item);
    }
}
