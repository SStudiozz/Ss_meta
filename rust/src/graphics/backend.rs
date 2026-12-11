//! Honest graphics-backend state and capability boundary.
//!
//! The phone graphics integration is not connected to Vulkan/EGL device creation
//! yet. This type tracks selection and reports unsupported operations without
//! claiming a GPU context or swapchain exists.

use std::ffi::c_void;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendKind {
    Vulkan,
    OpenGlEs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendState {
    Uninitialized,
    Selected,
    SurfaceAttached,
    Ready,
    Failed,
}

#[derive(Debug, Clone, Copy)]
pub struct NativeSurface(pub *mut c_void);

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
    pub state: BackendState,
    pub gpu_ready: bool,
    pub last_error: Option<GraphicsError>,
}

impl GraphicsBackend {
    pub fn new(kind: BackendKind) -> Self {
        Self {
            kind,
            initialized: false,
            state: BackendState::Uninitialized,
            gpu_ready: false,
            last_error: None,
        }
    }

    pub fn kind(&self) -> BackendKind {
        self.kind
    }

    pub fn select(&mut self) {
        if !self.initialized {
            self.state = BackendState::Selected;
        }
    }

    pub fn attach_surface(&mut self, surface: NativeSurface) -> Result<(), GraphicsError> {
        if surface.0.is_null() {
            let error = GraphicsError::SurfaceLost;
            self.last_error = Some(error.clone());
            self.state = BackendState::Failed;
            return Err(error);
        }
        let error = GraphicsError::NotImplemented(
            "ANativeWindow/EGL/Vulkan surface attachment is not wired".into()
        );
        self.last_error = Some(error.clone());
        self.state = BackendState::Failed;
        Err(error)
    }

    pub fn try_create_device(&mut self) -> Result<(), GraphicsError> {
        let error = GraphicsError::NotImplemented(match self.kind {
            BackendKind::Vulkan => "Vulkan instance/device/swapchain creation is not wired".into(),
            BackendKind::OpenGlEs => "EGL display/context/surface creation is not wired".into(),
        });
        self.last_error = Some(error.clone());
        self.gpu_ready = false;
        self.initialized = false;
        self.state = BackendState::Failed;
        Err(error)
    }
}
