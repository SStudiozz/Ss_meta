package com.sstudiozz.ssmeta;

import android.content.SharedPreferences;
import android.graphics.Color;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.widget.FrameLayout;
import android.widget.TextView;

import androidx.appcompat.app.AppCompatActivity;

/**
 * Android GPU presentation smoke test.
 *
 * The SurfaceView buffer is allocated at the selected render scale. Android's
 * compositor scales that lower-resolution buffer to the view's physical size.
 * This reduces the dimensions of the actual Vulkan swapchain / EGL window
 * buffer; it is not merely a smaller viewport inside a full-size buffer.
 */
public final class GraphicsActivity extends AppCompatActivity
        implements SurfaceHolder.Callback, SharedPreferences.OnSharedPreferenceChangeListener {

    private static final String PREFS_NAME = "ssmeta_settings";
    private static final String KEY_RENDER_SCALE = "render_scale_percent";

    private final HandlerThread renderThread = new HandlerThread("SS_META-GPU");
    private Handler renderHandler;
    private TextView status;
    private TextView headPoseStatus;
    private float lastTouchX;
    private float lastTouchY;
    private SurfaceView surfaceView;
    private SurfaceHolder surfaceHolder;
    private volatile boolean rendering;
    private volatile boolean surfaceAvailable;
    private int requestedBufferWidth;
    private int requestedBufferHeight;
    private int renderScalePercent = 70;

    private final Runnable renderLoop = new Runnable() {
        @Override public void run() {
            if (!rendering) return;
            if (!NativeBridge.drawGraphicsFrame()) {
                rendering = false;
                runOnUiThread(() -> status.setText("Graphics frame failed. Check native diagnostics."));
                NativeBridge.detachGraphicsSurface();
                return;
            }
            renderHandler.postDelayed(this, 16L);
        }
    };

    /** Hide only Android's status and navigation bars; transient bars remain swipe-revealable. */
    private void applyImmersiveMode() {
        if (android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.R) {
            android.view.WindowInsetsController controller = getWindow().getInsetsController();
            if (controller != null) {
                controller.setSystemBarsBehavior(
                        android.view.WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                controller.hide(
                        android.view.WindowInsets.Type.statusBars()
                                | android.view.WindowInsets.Type.navigationBars());
            }
        } else {
            getWindow().getDecorView().setSystemUiVisibility(
                    android.view.View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                            | android.view.View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                            | android.view.View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                            | android.view.View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                            | android.view.View.SYSTEM_UI_FLAG_FULLSCREEN
                            | android.view.View.SYSTEM_UI_FLAG_HIDE_NAVIGATION);
        }
    }

    @Override protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().setStatusBarColor(Color.rgb(8, 12, 20));
        getWindow().setNavigationBarColor(Color.rgb(8, 12, 20));

        renderScalePercent = SettingsManager.getRenderScalePercent(this);
        getSharedPreferences(PREFS_NAME, MODE_PRIVATE)
                .registerOnSharedPreferenceChangeListener(this);

        renderThread.start();
        renderHandler = new Handler(renderThread.getLooper());

        FrameLayout root = new FrameLayout(this);
        root.setBackgroundColor(Color.rgb(8, 12, 20));

        surfaceView = new SurfaceView(this);
        surfaceHolder = surfaceView.getHolder();
        surfaceHolder.addCallback(this);
        surfaceView.setOnTouchListener((view, event) -> {
            switch (event.getActionMasked()) {
                case MotionEvent.ACTION_DOWN:
                    lastTouchX = event.getX();
                    lastTouchY = event.getY();
                    return true;
                case MotionEvent.ACTION_MOVE:
                    float dx = event.getX() - lastTouchX;
                    float dy = event.getY() - lastTouchY;
                    lastTouchX = event.getX();
                    lastTouchY = event.getY();
                    NativeBridge.applyTouchHeadSwipe(dx, dy, 0.18f);
                    updateHeadPoseLabel();
                    return true;
                case MotionEvent.ACTION_UP:
                case MotionEvent.ACTION_CANCEL:
                    return true;
                default:
                    return true;
            }
        });
        root.addView(surfaceView, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT,
                FrameLayout.LayoutParams.MATCH_PARENT));

        status = new TextView(this);
        status.setText("Waiting for Android graphics surface…");
        status.setTextColor(Color.WHITE);
        status.setTextSize(13f);
        status.setPadding(18, 14, 18, 14);
        status.setBackgroundColor(0xB8000000);
        FrameLayout.LayoutParams statusParams = new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT,
                FrameLayout.LayoutParams.WRAP_CONTENT,
                Gravity.TOP);
        root.addView(status, statusParams);

        headPoseStatus = new TextView(this);
        headPoseStatus.setTextColor(Color.WHITE);
        headPoseStatus.setTextSize(13f);
        headPoseStatus.setPadding(18, 14, 18, 14);
        headPoseStatus.setBackgroundColor(0xB8000000);
        headPoseStatus.setText("Swipe to turn virtual head · tap here to recenter");
        headPoseStatus.setOnClickListener(v -> {
            NativeBridge.resetTouchHeadPose();
            updateHeadPoseLabel();
        });
        FrameLayout.LayoutParams headPoseParams = new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT,
                FrameLayout.LayoutParams.WRAP_CONTENT,
                Gravity.BOTTOM);
        root.addView(headPoseStatus, headPoseParams);

        setContentView(root);
        applyImmersiveMode();
    }

    private void updateHeadPoseLabel() {
        if (headPoseStatus == null) return;
        headPoseStatus.setText(String.format(
                java.util.Locale.US,
                "Touch head pose · Yaw %.1f° · Pitch %.1f°   (tap to recenter)",
                NativeBridge.getTouchHeadYaw(),
                NativeBridge.getTouchHeadPitch()));
    }

    @Override public void surfaceCreated(SurfaceHolder holder) {
        surfaceAvailable = true;
        surfaceView.post(() -> applyRenderScale(holder));
    }

    /**
     * SurfaceView's buffer dimensions are the real render dimensions. The
     * Android compositor upscales the buffer to the unchanged on-screen view.
     */
    private void applyRenderScale(SurfaceHolder holder) {
        if (!surfaceAvailable || isFinishing()) return;
        int viewWidth = surfaceView.getWidth();
        int viewHeight = surfaceView.getHeight();
        if (viewWidth <= 0 || viewHeight <= 0) return;

        int targetWidth = Math.max(1, Math.round(viewWidth * renderScalePercent / 100f));
        int targetHeight = Math.max(1, Math.round(viewHeight * renderScalePercent / 100f));
        requestedBufferWidth = targetWidth;
        requestedBufferHeight = targetHeight;

        android.graphics.Rect current = holder.getSurfaceFrame();
        if (current.width() != targetWidth || current.height() != targetHeight) {
            rendering = false;
            renderHandler.post(() -> {
                renderHandler.removeCallbacks(renderLoop);
                NativeBridge.detachGraphicsSurface();
            });
            holder.setFixedSize(targetWidth, targetHeight);
            runOnUiThread(() -> status.setText(
                    "Allocating " + renderScalePercent + "% render buffer (" +
                    targetWidth + " × " + targetHeight + ")…"));
        } else {
            attachAndStart(holder, targetWidth, targetHeight);
        }
    }

    private void attachAndStart(SurfaceHolder holder, int width, int height) {
        renderHandler.post(() -> {
            rendering = false;
            renderHandler.removeCallbacks(renderLoop);
            NativeBridge.detachGraphicsSurface();
            String result = NativeBridge.attachGraphicsSurface(holder.getSurface(), true);
            String display = result + "\nRender buffer: " + width + " × " + height +
                    " (" + renderScalePercent + "%; Android compositor upscales to display)";
            runOnUiThread(() -> status.setText(display));
            rendering = result.startsWith("ready:");
            if (rendering) renderHandler.post(renderLoop);
        });
    }

    @Override public void surfaceChanged(
            SurfaceHolder holder, int format, int width, int height) {
        if (!surfaceAvailable || width <= 0 || height <= 0) return;
        if (requestedBufferWidth == 0 || requestedBufferHeight == 0) {
            applyRenderScale(holder);
            return;
        }
        if (width == requestedBufferWidth && height == requestedBufferHeight) {
            attachAndStart(holder, width, height);
        }
    }

    @Override public void surfaceDestroyed(SurfaceHolder holder) {
        surfaceAvailable = false;
        rendering = false;
        renderHandler.post(() -> {
            renderHandler.removeCallbacks(renderLoop);
            NativeBridge.detachGraphicsSurface();
        });
    }

    @Override public void onSharedPreferenceChanged(SharedPreferences prefs, String key) {
        if (KEY_RENDER_SCALE.equals(key)) {
            renderScalePercent = SettingsManager.getRenderScalePercent(this);
            if (surfaceView != null) surfaceView.post(() -> applyRenderScale(surfaceHolder));
        }
    }

    @Override protected void onResume() {\n        super.onResume();\n        applyImmersiveMode();\n    }\n\n    @Override public void onWindowFocusChanged(boolean hasFocus) {\n        super.onWindowFocusChanged(hasFocus);\n        if (hasFocus) applyImmersiveMode();\n    }\n\n    @Override protected void onPause() {
        rendering = false;
        if (renderHandler != null) {
            renderHandler.post(() -> {
                renderHandler.removeCallbacks(renderLoop);
                NativeBridge.detachGraphicsSurface();
            });
        }
        super.onPause();
    }

    @Override protected void onDestroy() {
        getSharedPreferences(PREFS_NAME, MODE_PRIVATE)
                .unregisterOnSharedPreferenceChangeListener(this);
        rendering = false;
        renderThread.quitSafely();
        super.onDestroy();
    }
}
