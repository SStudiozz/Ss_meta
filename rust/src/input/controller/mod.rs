//! Controller editor model, actions, touch routing, profile JSON.

mod model;
mod validation;
mod actions;
mod editor_ops;
mod touch_router;
mod json_codec;

pub use actions::*;
pub use editor_ops::*;
pub use model::*;
pub use touch_router::*;
pub use validation::*;
pub use json_codec::{profile_from_json, profile_to_json};

use once_cell::sync::Lazy;
use std::sync::Mutex;

static ACTIVE: Lazy<Mutex<ControllerRuntime>> = Lazy::new(|| Mutex::new(ControllerRuntime::new()));

pub struct ControllerRuntime {
    pub profile: ControllerProfile,
    pub router: TouchRouter,
    pub undo: UndoStack,
}

impl ControllerRuntime {
    pub fn new() -> Self {
        let profile = ControllerProfile::default_layout();
        let mut router = TouchRouter::new();
        router.rebuild_hit_order(&profile);
        Self {
            profile,
            router,
            undo: UndoStack::new(64),
        }
    }

    pub fn apply_profile(&mut self, profile: ControllerProfile) -> Result<(), ValidationError> {
        let profile = migrate_profile(profile)?;
        self.router.cancel_all(&self.profile);
        self.profile = profile;
        self.router.rebuild_hit_order(&self.profile);
        self.router.actions.reset_all();
        Ok(())
    }

    pub fn to_json(&self) -> Result<String, String> {
        Ok(profile_to_json(&self.profile))
    }

    pub fn from_json(json: &str) -> Result<ControllerProfile, String> {
        let p = profile_from_json(json)?;
        migrate_profile(p).map_err(|e| e.to_string())
    }
}

pub fn with_controller<R>(f: impl FnOnce(&mut ControllerRuntime) -> R) -> R {
    f(&mut ACTIVE.lock().unwrap())
}

pub fn serialize_profile(p: &ControllerProfile) -> Result<String, String> {
    Ok(profile_to_json(p))
}

pub fn deserialize_profile(json: &str) -> Result<ControllerProfile, String> {
    ControllerRuntime::from_json(json)
}
