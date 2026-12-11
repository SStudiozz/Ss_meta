#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    Vulkan,
    OpenGlEs,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphicsError {
    NotImplemented(String),
    Unavailable(String),
    SurfaceLost,
}

impl std::fmt::Display for GraphicsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GraphicsError::NotImplemented(s) => write!(f, "not implemented: {}", s),
            GraphicsError::Unavailable(s) => write!(f, "unavailable: {}", s),
            GraphicsError::SurfaceLost => write!(f, "surface lost"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct GraphicsInitResult {
    pub backend: BackendKind,
    pub success: bool,
    pub message: String,
}

#[derive(Debug)]
pub struct GraphicsBackend {
    pub kind: BackendKind,
    pub initialized: bool,
}

impl GraphicsBackend {
    pub fn kind(&self) -> BackendKind {
        self.kind
    }
}
