//! OpenGL ES / EGL path for VTA.

use crate::graphics::{BackendKind, GraphicsBackend, GraphicsError, NativeSurface};

pub struct GlesPath {
    pub backend: GraphicsBackend,
}

impl GlesPath {
    pub fn new() -> Self {
        let mut backend = GraphicsBackend::new(BackendKind::OpenGlEs);
        backend.select();
        Self { backend }
    }

    pub fn attach(&mut self, surface: NativeSurface) -> Result<(), GraphicsError> {
        self.backend.attach_surface(surface)
    }

    pub fn create_context(&mut self) -> Result<(), GraphicsError> {
        self.backend.try_create_device()
    }

    pub fn status(&self) -> String {
        format!("gles state={:?} gpu_ready={} err={:?}", self.backend.state, self.backend.gpu_ready, self.backend.last_error)
    }
}

impl Default for GlesPath {
    fn default() -> Self { Self::new() }
}
