//! Runtime capability reporting based on explicit Android device probes.
//!
//! Hardware feature availability is not the same as a working graphics device:
//! the Vulkan/EGL context and swapchain paths still have to initialize separately.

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
    /// Start conservatively until Android supplies a device feature snapshot.
    pub fn detect() -> Self {
        Self::from_device_probe(false, false, false)
    }

    /// Build the capability snapshot from Android PackageManager / sensor probes.
    pub fn from_device_probe(vulkan: bool, gles: bool, motion: bool) -> Self {
        let preferred_graphics = match (vulkan, gles) {
            (true, true) => GraphicsApiPreference::VulkanPreferredOpenGlFallback,
            (true, false) => GraphicsApiPreference::Vulkan,
            (false, true) => GraphicsApiPreference::OpenGlEs,
            (false, false) => GraphicsApiPreference::None,
        };
        Self {
            preferred_graphics,
            supports_vulkan: vulkan,
            supports_gles: gles,
            supports_motion_sensors: motion,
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

#[cfg(test)]
mod tests {
    use super::{GraphicsApiPreference, RuntimeCapabilities};

    #[test]
    fn unknown_device_does_not_claim_hardware_support() {
        let caps = RuntimeCapabilities::detect();
        assert_eq!(caps.preferred_graphics, GraphicsApiPreference::None);
        assert!(!caps.supports_vulkan);
        assert!(!caps.supports_gles);
        assert!(!caps.supports_motion_sensors);
    }

    #[test]
    fn selects_only_probed_graphics_backends() {
        let both = RuntimeCapabilities::from_device_probe(true, true, true);
        assert_eq!(both.preferred_graphics, GraphicsApiPreference::VulkanPreferredOpenGlFallback);

        let vulkan_only = RuntimeCapabilities::from_device_probe(true, false, false);
        assert_eq!(vulkan_only.preferred_graphics, GraphicsApiPreference::Vulkan);

        let gles_only = RuntimeCapabilities::from_device_probe(false, true, false);
        assert_eq!(gles_only.preferred_graphics, GraphicsApiPreference::OpenGlEs);

        let neither = RuntimeCapabilities::from_device_probe(false, false, false);
        assert_eq!(neither.preferred_graphics, GraphicsApiPreference::None);
    }

    #[test]
    fn phone_probe_never_claims_system_openxr_runtime() {
        let caps = RuntimeCapabilities::from_device_probe(true, true, true);
        assert!(!caps.is_system_openxr_runtime);
        assert_eq!(caps.max_views, 1);
    }
}
