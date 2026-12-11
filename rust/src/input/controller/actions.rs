//! OpenXR-style action path registry (VTA internal — not system OpenXR sync).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionValueType {
    Boolean,
    Float,
    Vector2,
    PoseUnsupported,
}

#[derive(Debug, Clone, Copy)]
pub struct ActionDef {
    pub path: &'static str,
    pub value_type: ActionValueType,
}

pub static KNOWN_ACTIONS: &[ActionDef] = &[
    ActionDef { path: "/user/hand/left/input/thumbstick", value_type: ActionValueType::Vector2 },
    ActionDef { path: "/user/hand/left/input/trigger/value", value_type: ActionValueType::Float },
    ActionDef { path: "/user/hand/left/input/squeeze/value", value_type: ActionValueType::Float },
    ActionDef { path: "/user/hand/left/input/select/click", value_type: ActionValueType::Boolean },
    ActionDef { path: "/user/hand/left/input/menu/click", value_type: ActionValueType::Boolean },
    ActionDef { path: "/user/hand/right/input/thumbstick", value_type: ActionValueType::Vector2 },
    ActionDef { path: "/user/hand/right/input/trigger/value", value_type: ActionValueType::Float },
    ActionDef { path: "/user/hand/right/input/squeeze/value", value_type: ActionValueType::Float },
    ActionDef { path: "/user/hand/right/input/select/click", value_type: ActionValueType::Boolean },
    ActionDef { path: "/user/hand/right/input/a/click", value_type: ActionValueType::Boolean },
    ActionDef { path: "/user/hand/right/input/b/click", value_type: ActionValueType::Boolean },
    ActionDef { path: "/user/hand/right/input/x/click", value_type: ActionValueType::Boolean },
    ActionDef { path: "/user/hand/right/input/y/click", value_type: ActionValueType::Boolean },
];

pub fn lookup_action(path: &str) -> Option<&'static ActionDef> {
    KNOWN_ACTIONS.iter().find(|a| a.path == path)
}

pub fn is_known_action(path: &str) -> bool {
    lookup_action(path).is_some()
}

pub fn action_type(path: &str) -> Option<ActionValueType> {
    lookup_action(path).map(|a| a.value_type)
}

pub fn validate_action_for_control(path: &str) -> Result<ActionValueType, String> {
    if path.is_empty() {
        return Err("empty action path".into());
    }
    match lookup_action(path) {
        None => Err(format!("unknown action: {}", path)),
        Some(a) if a.value_type == ActionValueType::PoseUnsupported => {
            Err(format!("pose action unsupported: {}", path))
        }
        Some(a) => Ok(a.value_type),
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ActionStateBool {
    pub value: bool,
    pub changed: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ActionStateFloat {
    pub value: f32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ActionStateVec2 {
    pub x: f32,
    pub y: f32,
}
