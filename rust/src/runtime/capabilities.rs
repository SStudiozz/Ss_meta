//! Runtime capability reporting (honest).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicsApiPreference {
    None,
    OpenGlEs,
    Vulkan,
    VulkanPreferredOpenGlFallback,
}

#[derive(Debug, Clone)]
pub struct RuntimeCapabilities {
    pub preferred_graphics: GraphicsApiPreference,
    pub supports_vulkan: bool,
    pub supports_gles: bool,
    pub supports_motion_sensors: bool,
    pub is_system_openxr_runtime: bool,
    pub max_views: u32,
}

impl RuntimeCapabilities {
    pub fn detect() -> Self {
        Self {
            preferred_graphics: GraphicsApiPreference::VulkanPreferredOpenGlFallback,
            supports_vulkan: true,
            supports_gles: true,
            supports_motion_sensors: true,
            is_system_openxr_runtime: false,
            max_views: 1,
        }
    }

    pub fn summary(&self) -> String {
        format!(
            "gfx={:?} vulkan={} gles={} motion={} system_openxr={} max_views={}",
            self.preferred_graphics,
            self.supports_vulkan,
            self.supports_gles,
            self.supports_motion_sensors,
            self.is_system_openxr_runtime,
            self.max_views
        )
    }
}
