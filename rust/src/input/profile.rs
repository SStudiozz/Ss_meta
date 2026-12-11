use super::buttons::ButtonId;
use super::stick::StickId;

#[derive(Debug, Clone)]
pub struct StickLayout {
    pub stick: StickId,
    pub center_x: f32,
    pub center_y: f32,
    pub radius_fraction: f32,
    pub deadzone: f32,
}

impl Default for StickLayout {
    fn default() -> Self {
        Self {
            stick: StickId::Left,
            center_x: 0.2,
            center_y: 0.75,
            radius_fraction: 0.12,
            deadzone: 0.12,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ButtonBinding {
    pub id: ButtonId,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub size: f32,
}

#[derive(Debug, Clone)]
pub struct ControlProfile {
    pub name: String,
    pub package_filter: String,
    pub left_stick: StickLayout,
    pub right_stick: StickLayout,
    pub buttons: Vec<ButtonBinding>,
    pub touch_look_sensitivity: f32,
    pub motion_yaw_sensitivity: f32,
    pub motion_pitch_sensitivity: f32,
    pub motion_enabled: bool,
}

impl ControlProfile {
    pub fn default_flat() -> Self {
        Self {
            name: "Default Flat".into(),
            package_filter: "*".into(),
            left_stick: StickLayout {
                stick: StickId::Left,
                center_x: 0.18,
                center_y: 0.78,
                radius_fraction: 0.11,
                deadzone: 0.12,
            },
            right_stick: StickLayout {
                stick: StickId::Right,
                center_x: 0.82,
                center_y: 0.78,
                radius_fraction: 0.11,
                deadzone: 0.12,
            },
            buttons: vec![
                ButtonBinding { id: ButtonId::A, label: "A".into(), x: 0.88, y: 0.55, size: 0.06 },
                ButtonBinding { id: ButtonId::B, label: "B".into(), x: 0.78, y: 0.48, size: 0.06 },
                ButtonBinding { id: ButtonId::X, label: "X".into(), x: 0.78, y: 0.62, size: 0.06 },
                ButtonBinding { id: ButtonId::Y, label: "Y".into(), x: 0.68, y: 0.55, size: 0.06 },
            ],
            touch_look_sensitivity: 1.0,
            motion_yaw_sensitivity: 1.0,
            motion_pitch_sensitivity: 1.0,
            motion_enabled: false,
        }
    }
}
