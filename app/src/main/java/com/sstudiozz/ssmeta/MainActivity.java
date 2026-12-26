package com.sstudiozz.ssmeta;

import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.view.Menu;
import android.view.MenuItem;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;

import androidx.activity.result.ActivityResultLauncher;
import androidx.activity.result.contract.ActivityResultContracts;
import androidx.annotation.NonNull;
import androidx.appcompat.app.AlertDialog;
import androidx.appcompat.app.AppCompatActivity;
import androidx.appcompat.widget.Toolbar;
import androidx.core.content.ContextCompat;

import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** Home screen for the local package inventory and VTA prototype. */
public class MainActivity extends AppCompatActivity {

    private static final String TAG = "MainActivity";

    private TextView statusNative;
    private TextView libraryTitle;
    private TextView libraryItems;
    private TextView libraryMessage;
    private LinearLayout libraryEntries;
    private Button btnImport;
    private ActivityResultLauncher<String[]> apkPicker;
    private final ExecutorService importExecutor = Executors.newSingleThreadExecutor();
    private PhoneMotionInput phoneMotionInput;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        phoneMotionInput = new PhoneMotionInput(this);
        apkPicker = registerForActivityResult(new ActivityResultContracts.OpenDocument(), uri -> {
            if (uri != null) importArchiveInBackground(uri);
        });

        Toolbar toolbar = findViewById(R.id.toolbar);
        setSupportActionBar(toolbar);
        if (getSupportActionBar() != null) {
            getSupportActionBar().setTitle(R.string.app_name);
        }

        statusNative = findViewById(R.id.status_native);
        libraryTitle = findViewById(R.id.empty_state_title);
        libraryItems = findViewById(R.id.library_items);
        libraryMessage = findViewById(R.id.library_message);
        libraryEntries = findViewById(R.id.library_entries);
        TextView emptySubtitle = findViewById(R.id.empty_state_subtitle);
        btnImport = findViewById(R.id.btn_import);
        Button btnDiagnostics = findViewById(R.id.btn_diagnostics);
        Button btnSettings = findViewById(R.id.btn_settings);
        Button btnGraphicsTest = findViewById(R.id.btn_graphics_test);

        emptySubtitle.setText(R.string.local_library_subtitle);
        btnImport.setOnClickListener(v -> onImportClicked());
        btnDiagnostics.setOnClickListener(v ->
                startActivity(new Intent(this, DiagnosticsActivity.class)));
        btnSettings.setOnClickListener(v ->
                startActivity(new Intent(this, SettingsActivity.class)));
        btnGraphicsTest.setOnClickListener(v ->
                startActivity(new Intent(this, GraphicsActivity.class)));

        updateNativeStatus();
        updateLibrary();
        Logger.info(TAG, "MainActivity created");
    }

    @Override
    protected void onResume() {
        super.onResume();
        applyKeepScreenOn();
        updateNativeStatus();
        updateLibrary();
        if (SettingsManager.isMotionInputEnabled(this)) {
            if (!phoneMotionInput.start()) {
                Logger.warn(TAG, "Phone rotation-vector sensor is not available");
            }
        } else {
            phoneMotionInput.stop();
        }
    }

    @Override
    protected void onPause() {
        phoneMotionInput.stop();
        getWindow().clearFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        importExecutor.shutdown();
        super.onDestroy();
    }

    private void applyKeepScreenOn() {
        if (SettingsManager.isKeepScreenOn(this)) {
            getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        } else {
            getWindow().clearFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        }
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
            statusNative.setTextColor(ContextCompat.getColor(this, R.color.status_ok));
        } else {
            String err = NativeBridge.getLoadError();
            if (err == null) err = "not attempted";
            statusNative.setText(getString(R.string.native_status_fail, err));
            statusNative.setTextColor(ContextCompat.getColor(this, R.color.status_error));
        }
    }

    private void updateLibrary() {
        List<LocalPackageLibrary.PackageEntry> entries = LocalPackageLibrary.getEntries(this);
        int count = entries.size();
        if (count == 0) {
            libraryTitle.setText(R.string.empty_library_title);
        } else {
            libraryTitle.setText(getString(R.string.local_library_count, count));
        }
        libraryItems.setText(count == 0
                ? R.string.local_library_empty : R.string.local_library_manage_hint);
        libraryEntries.removeAllViews();

        for (LocalPackageLibrary.PackageEntry entry : entries) {
            LinearLayout row = new LinearLayout(this);
            row.setOrientation(LinearLayout.HORIZONTAL);
            row.setGravity(android.view.Gravity.CENTER_VERTICAL);
            row.setPadding(0, 8, 0, 8);

            TextView details = new TextView(this);
            details.setText(entry.name + "\n" + entry.packageName
                    + " · v" + entry.version + " · " + entry.getFormattedSize());
            details.setTextColor(ContextCompat.getColor(this, R.color.primary_text));
            details.setTextSize(12f);
            details.setPadding(0, 0, 8, 0);
            row.addView(details, new LinearLayout.LayoutParams(
                    0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));

            Button remove = new Button(this);
            remove.setText(R.string.remove);
            remove.setAllCaps(false);
            remove.setOnClickListener(v -> confirmRemove(entry));
            row.addView(remove, new LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.WRAP_CONTENT,
                    LinearLayout.LayoutParams.WRAP_CONTENT));
            libraryEntries.addView(row);
            View divider = new View(this);
            divider.setBackgroundColor(ContextCompat.getColor(this, R.color.divider));
            libraryEntries.addView(divider, new LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.MATCH_PARENT, 1));
        }
    }

    private void confirmRemove(LocalPackageLibrary.PackageEntry entry) {
        new AlertDialog.Builder(this)
                .setTitle(R.string.remove_local_package)
                .setMessage(getString(R.string.remove_local_package_message, entry.name))
                .setPositiveButton(R.string.remove, (dialog, which) -> {
                    if (LocalPackageLibrary.remove(this, entry)) {
                        libraryMessage.setText(R.string.local_package_removed);
                        updateLibrary();
                    } else {
                        Toast.makeText(this, R.string.remove_local_package_failed,
                                Toast.LENGTH_SHORT).show();
                    }
                })
                .setNegativeButton(android.R.string.cancel, null)
                .show();
    }

    private void onImportClicked() {
        if (SettingsManager.isConfirmImport(this)) {
            new AlertDialog.Builder(this)
                    .setTitle(R.string.import_confirm_title)
                    .setMessage(R.string.import_confirm_message)
                    .setPositiveButton(R.string.continue_label, (dialog, which) -> launchPicker())
                    .setNegativeButton(android.R.string.cancel, null)
                    .show();
        } else {
            launchPicker();
        }
    }

    private void launchPicker() {
        Logger.info(TAG, "Opening Android document picker for a local APK");
        apkPicker.launch(new String[]{
                "application/vnd.android.package-archive",
                "application/octet-stream"
        });
    }

    private void importArchiveInBackground(Uri uri) {
        btnImport.setEnabled(false);
        libraryMessage.setText(R.string.importing_apk);
        importExecutor.execute(() -> {
            LocalPackageLibrary.ImportResult result =
                    LocalPackageLibrary.importArchive(getApplicationContext(), uri);
            runOnUiThread(() -> {
                if (isFinishing() || isDestroyed()) return;
                btnImport.setEnabled(true);
                libraryMessage.setText(result.message);
                Toast.makeText(this, result.message, Toast.LENGTH_LONG).show();
                if (result.success) updateLibrary();
            });
        });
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
