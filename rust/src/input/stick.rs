#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StickId {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct StickState {
    pub x: f32,
    pub y: f32,
    pub active: bool,
}

pub fn normalize_stick(dx: f32, dy: f32, radius_px: f32, deadzone: f32) -> (f32, f32) {
    if radius_px <= 0.0 {
        return (0.0, 0.0);
    }
    let mut x = (dx / radius_px).clamp(-1.0, 1.0);
    let mut y = (dy / radius_px).clamp(-1.0, 1.0);
    let mag = (x * x + y * y).sqrt();
    if mag > 1.0 {
        x /= mag;
        y /= mag;
    }
    let mag = (x * x + y * y).sqrt();
    if mag < deadzone {
        return (0.0, 0.0);
    }
    let scale = (mag - deadzone) / (1.0 - deadzone);
    let inv = if mag > 0.0 { scale / mag } else { 0.0 };
    (x * inv, y * inv)
}
