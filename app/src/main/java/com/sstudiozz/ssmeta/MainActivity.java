package com.sstudiozz.ssmeta;

import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.view.Menu;
import android.view.MenuItem;
import android.view.View;
import android.widget.Button;
import android.widget.TextView;
import android.widget.Toast;

import androidx.activity.result.ActivityResultLauncher;
import androidx.activity.result.contract.ActivityResultContracts;
import androidx.annotation.NonNull;
import androidx.appcompat.app.AppCompatActivity;
import androidx.appcompat.widget.Toolbar;

/** Main screen for the local package inventory and VTA diagnostics. */
public class MainActivity extends AppCompatActivity {

    private static final String TAG = "MainActivity";

    private TextView statusNative;
    private TextView libraryTitle;
    private TextView libraryItems;
    private ActivityResultLauncher<String[]> apkPicker;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        apkPicker = registerForActivityResult(new ActivityResultContracts.OpenDocument(), uri -> {
            if (uri == null) return;
            LocalPackageLibrary.ImportResult result = LocalPackageLibrary.importArchive(this, uri);
            Toast.makeText(this, result.message, Toast.LENGTH_LONG).show();
            if (result.success) updateLibrary();
        });

        Toolbar toolbar = findViewById(R.id.toolbar);
        setSupportActionBar(toolbar);
        if (getSupportActionBar() != null) {
            getSupportActionBar().setTitle(R.string.app_name);
        }

        statusNative = findViewById(R.id.status_native);
        libraryTitle = findViewById(R.id.empty_state_title);
        libraryItems = findViewById(R.id.library_items);
        TextView emptySubtitle = findViewById(R.id.empty_state_subtitle);
        Button btnImport = findViewById(R.id.btn_import);
        Button btnDiagnostics = findViewById(R.id.btn_diagnostics);
        Button btnSettings = findViewById(R.id.btn_settings);

        emptySubtitle.setText(R.string.local_library_subtitle);
        btnImport.setOnClickListener(v -> onImportClicked());
        btnDiagnostics.setOnClickListener(v ->
                startActivity(new Intent(this, DiagnosticsActivity.class)));
        btnSettings.setOnClickListener(v ->
                startActivity(new Intent(this, SettingsActivity.class)));

        updateNativeStatus();
        updateLibrary();
        Logger.info(TAG, "MainActivity created");
    }

    @Override
    protected void onResume() {
        super.onResume();
        updateNativeStatus();
        updateLibrary();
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
            if (err == null) err = "not attempted";
            statusNative.setText(getString(R.string.native_status_fail, err));
            statusNative.setTextColor(getResources().getColor(R.color.status_error, getTheme()));
        }
    }

    private void updateLibrary() {
        int count = LocalPackageLibrary.getCount(this);
        if (count == 0) {
            libraryTitle.setText(R.string.empty_library_title);
        } else {
            libraryTitle.setText(getString(R.string.local_library_count, count));
        }
        libraryItems.setText(LocalPackageLibrary.getSummary(this));
    }

    private void onImportClicked() {
        Logger.info(TAG, "Opening Android document picker for a local APK");
        apkPicker.launch(new String[]{"application/vnd.android.package-archive", "application/octet-stream"});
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
