package com.sstudiozz.ssmeta;

import android.graphics.Color;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.view.Gravity;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.widget.FrameLayout;
import android.widget.TextView;

import androidx.appcompat.app.AppCompatActivity;

/**
 * On-device graphics smoke test. Tries Vulkan presentation first and falls
 * back to an EGL/OpenGL ES 3 window surface if Vulkan is unavailable.
 */
public final class GraphicsActivity extends AppCompatActivity implements SurfaceHolder.Callback {

    private final HandlerThread renderThread = new HandlerThread("SS_META-GPU");
    private Handler renderHandler;
    private TextView status;
    private volatile boolean rendering;
    private boolean surfaceAvailable;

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

    @Override protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().setStatusBarColor(Color.rgb(8, 12, 20));
        getWindow().setNavigationBarColor(Color.rgb(8, 12, 20));

        renderThread.start();
        renderHandler = new Handler(renderThread.getLooper());

        FrameLayout root = new FrameLayout(this);
        root.setBackgroundColor(Color.rgb(8, 12, 20));

        SurfaceView surfaceView = new SurfaceView(this);
        surfaceView.getHolder().addCallback(this);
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

        setContentView(root);
    }

    @Override public void surfaceCreated(SurfaceHolder holder) {
        surfaceAvailable = true;
        attachAndStart(holder);
    }

    private void attachAndStart(SurfaceHolder holder) {
        renderHandler.post(() -> {
            rendering = false;
            renderHandler.removeCallbacks(renderLoop);
            NativeBridge.detachGraphicsSurface();
            String result = NativeBridge.attachGraphicsSurface(holder.getSurface(), true);
            runOnUiThread(() -> status.setText(result));
            rendering = result.startsWith("ready:");
            if (rendering) renderHandler.post(renderLoop);
        });
    }

    @Override public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
        if (surfaceAvailable && width > 0 && height > 0) attachAndStart(holder);
    }

    @Override public void surfaceDestroyed(SurfaceHolder holder) {
        surfaceAvailable = false;
        rendering = false;
        renderHandler.post(() -> {
            renderHandler.removeCallbacks(renderLoop);
            NativeBridge.detachGraphicsSurface();
        });
    }

    @Override protected void onPause() {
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
        rendering = false;
        renderThread.quitSafely();
        super.onDestroy();
    }
}
