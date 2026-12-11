#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ButtonId {
    A,
    B,
    X,
    Y,
    Menu,
    System,
    GripLeft,
    GripRight,
    TriggerLeft,
    TriggerRight,
    ThumbLeft,
    ThumbRight,
    Custom(u8),
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ButtonState {
    pub pressed: bool,
    pub touched: bool,
}
