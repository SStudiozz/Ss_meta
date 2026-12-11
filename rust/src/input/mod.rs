//! Touchscreen dual-stick + buttons + motion + controller editor subsystem.

mod stick;
mod buttons;
mod motion;
mod profile;
mod state;
pub mod controller;

pub use buttons::{ButtonId, ButtonState};
pub use motion::{HeadOrientation, MotionSample, Quat, apply_calibration, quat_from_rotation_vector};
pub use profile::{ControlProfile, StickLayout, ButtonBinding};
pub use state::InputState;
pub use stick::{StickId, StickState, normalize_stick};
pub use controller::{
    ControllerProfile, Control, ControlType, TouchRouter, TouchEvent, PointerPhase,
    with_controller, serialize_profile, deserialize_profile, EditorOp, apply_op,
    validate_profile, KNOWN_ACTIONS, is_known_action,
};

use once_cell::sync::Lazy;
use std::sync::Mutex;

static INPUT: Lazy<Mutex<InputState>> = Lazy::new(|| Mutex::new(InputState::new()));

pub fn with_input<R>(f: impl FnOnce(&mut InputState) -> R) -> R {
    f(&mut INPUT.lock().unwrap())
}
