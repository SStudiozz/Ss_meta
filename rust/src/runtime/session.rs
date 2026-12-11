//! Session lifecycle states (subset of OpenXR session states).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Idle,
    Ready,
    Synchronized,
    Visible,
    Focused,
    Stopping,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionError {
    NoInstance,
    AlreadyRunning,
    InvalidTransition { from: SessionState, to: SessionState },
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionError::NoInstance => write!(f, "no instance"),
            SessionError::AlreadyRunning => write!(f, "session already running"),
            SessionError::InvalidTransition { from, to } => {
                write!(f, "invalid session transition {:?} -> {:?}", from, to)
            }
        }
    }
}

#[derive(Debug)]
pub struct Session {
    pub state: SessionState,
}

impl Session {
    pub fn start() -> Result<Self, SessionError> {
        Ok(Self {
            state: SessionState::Ready,
        })
    }

    pub fn transition(&mut self, to: SessionState) -> Result<(), SessionError> {
        let valid = matches!(
            (self.state, to),
            (SessionState::Idle, SessionState::Ready)
                | (SessionState::Ready, SessionState::Synchronized)
                | (SessionState::Synchronized, SessionState::Visible)
                | (SessionState::Visible, SessionState::Focused)
                | (SessionState::Focused, SessionState::Visible)
                | (SessionState::Visible, SessionState::Synchronized)
                | (SessionState::Synchronized, SessionState::Stopping)
                | (SessionState::Visible, SessionState::Stopping)
                | (SessionState::Focused, SessionState::Stopping)
                | (SessionState::Stopping, SessionState::Idle)
                | (SessionState::Ready, SessionState::Stopping)
                | (SessionState::Ready, SessionState::Idle)
        );
        if !valid && self.state != to {
            return Err(SessionError::InvalidTransition {
                from: self.state,
                to,
            });
        }
        self.state = to;
        Ok(())
    }
}
