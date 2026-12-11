package com.sstudiozz.ssmeta;

import android.content.Intent;
import android.os.Bundle;
import android.view.Menu;
import android.view.MenuItem;
import android.view.View;
import android.widget.Button;
import android.widget.TextView;
import android.widget.Toast;

import androidx.annotation.NonNull;
import androidx.appcompat.app.AppCompatActivity;
import androidx.appcompat.widget.Toolbar;

/**
 * Main screen: branding, empty library, system status, tools.
 * Theme/appearance settings removed — app uses the fixed dark professional theme.
 */
public class MainActivity extends AppCompatActivity {

    private static final String TAG = "MainActivity";

    private TextView statusNative;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        Toolbar toolbar = findViewById(R.id.toolbar);
        setSupportActionBar(toolbar);
        if (getSupportActionBar() != null) {
            getSupportActionBar().setTitle(R.string.app_name);
        }

        statusNative = findViewById(R.id.status_native);
        TextView emptyTitle = findViewById(R.id.empty_state_title);
        TextView emptySubtitle = findViewById(R.id.empty_state_subtitle);
        Button btnImport = findViewById(R.id.btn_import);
        Button btnDiagnostics = findViewById(R.id.btn_diagnostics);
        Button btnSettings = findViewById(R.id.btn_settings);

        emptyTitle.setText(R.string.empty_library_title);
        emptySubtitle.setText(R.string.empty_library_subtitle);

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

    private void updateNativeStatus() {
        if (!SettingsManager.isShowNativeStatus(this)) {
            statusNative.setVisibility(View.GONE);
            return;
        }
        statusNative.setVisibility(View.VISIBLE);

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
        Logger.info(TAG, "Import button pressed (prototype)");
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
