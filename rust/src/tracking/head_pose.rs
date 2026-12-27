//! Touch-driven two-axis virtual head orientation.
//!
//! Angles are stored in degrees. Positive yaw turns right; positive pitch looks up.

use glam::{EulerRot, Quat};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeadPose {
    pub yaw_degrees: f32,
    pub pitch_degrees: f32,
}

impl HeadPose {
    pub const MAX_PITCH_DEGREES: f32 = 85.0;

    /// Apply a touchscreen drag. Positive dx turns right; dragging upward looks up.
    pub fn apply_swipe(&mut self, dx_pixels: f32, dy_pixels: f32, degrees_per_pixel: f32) {
        if !dx_pixels.is_finite() || !dy_pixels.is_finite()
            || !degrees_per_pixel.is_finite() || degrees_per_pixel < 0.0
        {
            return;
        }

        self.yaw_degrees = (self.yaw_degrees + dx_pixels * degrees_per_pixel + 180.0)
            .rem_euclid(360.0) - 180.0;
        self.pitch_degrees = (self.pitch_degrees - dy_pixels * degrees_per_pixel)
            .clamp(-Self::MAX_PITCH_DEGREES, Self::MAX_PITCH_DEGREES);
    }

    pub fn recenter(&mut self) {
        *self = Self::default();
    }

    /// Orientation-only pose for the future OpenXR view-location path.
    pub fn orientation(&self) -> Quat {
        Quat::from_euler(
            EulerRot::YXZ,
            self.yaw_degrees.to_radians(),
            self.pitch_degrees.to_radians(),
            0.0,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::HeadPose;

    #[test]
    fn horizontal_swipe_turns_virtual_head_right_or_left() {
        let mut pose = HeadPose::default();
        pose.apply_swipe(100.0, 0.0, 0.2);
        assert!((pose.yaw_degrees - 20.0).abs() < 0.001);
        pose.apply_swipe(-50.0, 0.0, 0.2);
        assert!((pose.yaw_degrees - 10.0).abs() < 0.001);
    }

    #[test]
    fn vertical_swipe_changes_pitch_and_clamps_it() {
        let mut pose = HeadPose::default();
        pose.apply_swipe(0.0, -500.0, 0.2);
        assert_eq!(pose.pitch_degrees, HeadPose::MAX_PITCH_DEGREES);
        pose.apply_swipe(0.0, 1000.0, 0.2);
        assert_eq!(pose.pitch_degrees, -HeadPose::MAX_PITCH_DEGREES);
    }

    #[test]
    fn yaw_wraps_and_recenter_resets_both_axes() {
        let mut pose = HeadPose { yaw_degrees: 179.0, pitch_degrees: 12.0 };
        pose.apply_swipe(20.0, 0.0, 0.2);
        assert!((pose.yaw_degrees + 177.0).abs() < 0.001);
        pose.recenter();
        assert_eq!(pose, HeadPose::default());
    }

    #[test]
    fn invalid_swipe_values_are_ignored() {
        let mut pose = HeadPose::default();
        pose.apply_swipe(f32::NAN, 10.0, 0.2);
        pose.apply_swipe(10.0, 10.0, -1.0);
        assert_eq!(pose, HeadPose::default());
    }
}
