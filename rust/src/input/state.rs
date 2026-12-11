use super::buttons::{ButtonId, ButtonState};
use super::motion::{apply_calibration, quat_from_rotation_vector, HeadOrientation, MotionSample};
use super::profile::ControlProfile;
use super::stick::{normalize_stick, StickId, StickState};
use glam::Quat;
use std::collections::HashMap;

#[derive(Debug)]
pub struct InputState {
    pub left: StickState,
    pub right: StickState,
    pub buttons: HashMap<ButtonId, ButtonState>,
    pub head: HeadOrientation,
    pub profile: ControlProfile,
    calibration: Quat,
    calibrated: bool,
}

impl InputState {
    pub fn new() -> Self {
        Self {
            left: StickState::default(),
            right: StickState::default(),
            buttons: HashMap::new(),
            head: HeadOrientation::default(),
            profile: ControlProfile::default_flat(),
            calibration: Quat::IDENTITY,
            calibrated: false,
        }
    }

    pub fn set_stick_from_touch(&mut self, stick: StickId, dx_px: f32, dy_px: f32, radius_px: f32) {
        let deadzone = match stick {
            StickId::Left => self.profile.left_stick.deadzone,
            StickId::Right => self.profile.right_stick.deadzone,
        };
        let (x, y) = normalize_stick(dx_px, dy_px, radius_px, deadzone);
        let state = StickState { x, y, active: true };
        match stick {
            StickId::Left => self.left = state,
            StickId::Right => self.right = state,
        }
    }

    pub fn release_stick(&mut self, stick: StickId) {
        match stick {
            StickId::Left => self.left = StickState::default(),
            StickId::Right => self.right = StickState::default(),
        }
    }

    pub fn set_button(&mut self, id: ButtonId, pressed: bool) {
        self.buttons.entry(id).or_default().pressed = pressed;
    }

    pub fn is_pressed(&self, id: ButtonId) -> bool {
        self.buttons.get(&id).map(|b| b.pressed).unwrap_or(false)
    }

    pub fn update_motion(&mut self, sample: MotionSample) {
        if !self.profile.motion_enabled {
            return;
        }
        let q = quat_from_rotation_vector(sample.rx, sample.ry, sample.rz, sample.rw);
        if !self.calibrated {
            self.calibration = q;
            self.calibrated = true;
        }
        self.head = apply_calibration(
            q,
            self.calibration,
            self.profile.motion_yaw_sensitivity,
            self.profile.motion_pitch_sensitivity,
        );
    }

    pub fn recalibrate(&mut self) {
        self.calibrated = false;
    }

    pub fn set_profile(&mut self, profile: ControlProfile) {
        self.profile = profile;
    }
}
