//! Vulkan path for VTA.

use crate::graphics::{BackendKind, GraphicsBackend, GraphicsError, NativeSurface};

pub struct VulkanPath {
    pub backend: GraphicsBackend,
}

impl VulkanPath {
    pub fn new() -> Self {
        let mut backend = GraphicsBackend::new(BackendKind::Vulkan);
        backend.select();
        Self { backend }
    }

    pub fn attach(&mut self, surface: NativeSurface) -> Result<(), GraphicsError> {
        self.backend.attach_surface(surface)
    }

    pub fn create_device(&mut self) -> Result<(), GraphicsError> {
        self.backend.try_create_device()
    }

    pub fn status(&self) -> String {
        format!("vulkan state={:?} gpu_ready={} err={:?}", self.backend.state, self.backend.gpu_ready, self.backend.last_error)
    }
}

impl Default for VulkanPath {
    fn default() -> Self { Self::new() }
}
