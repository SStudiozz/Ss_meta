//! Touchscreen dual-stick + buttons + motion + controller editor subsystem.

mod stick;
mod buttons;
mod motion;
mod profile;
mod state;
// Controller editor submodules are incomplete and remain outside the compiled API.

pub use buttons::{ButtonId, ButtonState};
pub use glam::Quat;
pub use motion::{HeadOrientation, MotionSample, apply_calibration, quat_from_rotation_vector};
pub use profile::{ControlProfile, StickLayout, ButtonBinding};
pub use state::InputState;
pub use stick::{StickId, StickState, normalize_stick};

use once_cell::sync::Lazy;
use std::sync::Mutex;

static INPUT: Lazy<Mutex<InputState>> = Lazy::new(|| Mutex::new(InputState::new()));

pub fn with_input<R>(f: impl FnOnce(&mut InputState) -> R) -> R {
    f(&mut INPUT.lock().unwrap())
}
