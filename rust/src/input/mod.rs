//! Touchscreen dual-stick + buttons + motion-assisted head orientation.

mod stick;
mod buttons;
mod motion;
mod profile;
mod state;

pub use buttons::{ButtonId, ButtonState};
pub use motion::{HeadOrientation, MotionSample, apply_calibration, quat_from_rotation_vector};
pub use profile::{ControlProfile, StickLayout, ButtonBinding};
pub use state::InputState;
pub use stick::{StickId, StickState, normalize_stick};

use parking_lot::Mutex;
use once_cell::sync::Lazy;

static INPUT: Lazy<Mutex<InputState>> = Lazy::new(|| Mutex::new(InputState::new()));

pub fn with_input<R>(f: impl FnOnce(&mut InputState) -> R) -> R {
    f(&mut INPUT.lock())
}
