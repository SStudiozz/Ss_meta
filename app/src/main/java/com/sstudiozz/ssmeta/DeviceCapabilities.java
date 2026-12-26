package com.sstudiozz.ssmeta;

import android.app.ActivityManager;
import android.content.Context;
import android.content.pm.ConfigurationInfo;
import android.content.pm.PackageManager;
import android.hardware.Sensor;
import android.hardware.SensorManager;
import android.os.Build;

/**
 * Conservative Android hardware-feature probe.
 *
 * This reports platform-advertised capabilities only. It does not create a
 * Vulkan device, EGL context, surface, or swapchain.
 */
public final class DeviceCapabilities {

    private static final String FEATURE_VULKAN_LEVEL = "android.hardware.vulkan.level";

    private DeviceCapabilities() {}

    public static String detectAndApply(Context context) {
        Context appContext = context.getApplicationContext();
        PackageManager packageManager = appContext.getPackageManager();

        boolean supportsVulkan = Build.VERSION.SDK_INT >= Build.VERSION_CODES.N
                && packageManager.hasSystemFeature(FEATURE_VULKAN_LEVEL);

        boolean supportsGles3 = false;
        ActivityManager activityManager =
                (ActivityManager) appContext.getSystemService(Context.ACTIVITY_SERVICE);
        if (activityManager != null) {
            ConfigurationInfo info = activityManager.getDeviceConfigurationInfo();
            supportsGles3 = info != null && info.reqGlEsVersion >= 0x00030000;
        }

        boolean supportsRotationVector = false;
        SensorManager sensorManager =
                (SensorManager) appContext.getSystemService(Context.SENSOR_SERVICE);
        if (sensorManager != null) {
            supportsRotationVector =
                    sensorManager.getDefaultSensor(Sensor.TYPE_ROTATION_VECTOR) != null;
        }

        NativeBridge.setDetectedCapabilities(
                supportsVulkan,
                supportsGles3,
                supportsRotationVector
        );

        return NativeBridge.capabilities();
    }
}
