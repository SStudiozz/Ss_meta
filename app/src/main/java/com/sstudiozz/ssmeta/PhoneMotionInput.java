package com.sstudiozz.ssmeta;

import android.content.Context;
import android.hardware.Sensor;
import android.hardware.SensorEvent;
import android.hardware.SensorEventListener;
import android.hardware.SensorManager;

/**
 * Feeds the phone rotation-vector sensor into VTA's local input state.
 * This is an orientation input source, not positional tracking or a compositor.
 */
public final class PhoneMotionInput implements SensorEventListener {
    private final SensorManager sensorManager;
    private final Sensor rotationVectorSensor;
    private boolean registered;

    public PhoneMotionInput(Context context) {
        sensorManager = (SensorManager) context.getApplicationContext()
                .getSystemService(Context.SENSOR_SERVICE);
        rotationVectorSensor = sensorManager == null
                ? null : sensorManager.getDefaultSensor(Sensor.TYPE_ROTATION_VECTOR);
    }

    public boolean isAvailable() {
        return sensorManager != null && rotationVectorSensor != null;
    }

    public boolean start() {
        if (registered) return true;
        if (!isAvailable()) return false;

        boolean started = sensorManager.registerListener(
                this, rotationVectorSensor, SensorManager.SENSOR_DELAY_GAME);
        if (started) {
            registered = true;
            NativeBridge.setMotionEnabled(true);
            Logger.info("PhoneMotionInput", "Phone rotation-vector input enabled");
        }
        return started;
    }

    public void stop() {
        if (!registered) return;
        sensorManager.unregisterListener(this);
        registered = false;
        NativeBridge.setMotionEnabled(false);
        Logger.info("PhoneMotionInput", "Phone rotation-vector input paused");
    }

    @Override
    public void onSensorChanged(SensorEvent event) {
        if (!registered || event == null || event.values == null
                || event.sensor.getType() != Sensor.TYPE_ROTATION_VECTOR) {
            return;
        }

        float[] quaternion = new float[4];
        SensorManager.getQuaternionFromVector(quaternion, event.values);
        // Android returns [w, x, y, z]; VTA accepts [x, y, z, w].
        NativeBridge.updateMotion(
                quaternion[1], quaternion[2], quaternion[3], quaternion[0],
                event.timestamp);
    }

    @Override
    public void onAccuracyChanged(Sensor sensor, int accuracy) {
        // No calibration change is made automatically when sensor accuracy shifts.
    }
}
