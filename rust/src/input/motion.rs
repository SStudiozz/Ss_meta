use glam::{Quat, Vec3};

#[derive(Debug, Clone, Copy)]
pub struct MotionSample {
    pub rx: f32,
    pub ry: f32,
    pub rz: f32,
    pub rw: f32,
    pub timestamp_ns: i64,
}

#[derive(Debug, Clone, Copy)]
pub struct HeadOrientation {
    pub orientation: Quat,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
}

impl Default for HeadOrientation {
    fn default() -> Self {
        Self {
            orientation: Quat::IDENTITY,
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
        }
    }
}

pub fn quat_from_rotation_vector(rx: f32, ry: f32, rz: f32, rw: f32) -> Quat {
    let mut w = rw;
    if w.abs() < 1e-6 {
        let t = 1.0 - rx * rx - ry * ry - rz * rz;
        w = if t > 0.0 { t.sqrt() } else { 0.0 };
    }
    Quat::from_xyzw(rx, ry, rz, w).normalize()
}

pub fn apply_calibration(
    current: Quat,
    calibration: Quat,
    yaw_sensitivity: f32,
    pitch_sensitivity: f32,
) -> HeadOrientation {
    let relative = calibration.conjugate() * current;
    let (yaw, pitch, roll) = relative.to_euler(glam::EulerRot::YXZ);
    let yaw = yaw * yaw_sensitivity;
    let pitch = pitch * pitch_sensitivity;
    let adjusted = Quat::from_euler(glam::EulerRot::YXZ, yaw, pitch, roll);
    HeadOrientation {
        orientation: adjusted,
        yaw,
        pitch,
        roll,
    }
}

#[allow(dead_code)]
pub fn forward_vector(q: Quat) -> Vec3 {
    q * -Vec3::Z
}
