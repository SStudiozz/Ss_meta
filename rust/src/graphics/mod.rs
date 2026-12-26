//! Graphics backends: Vulkan and OpenGL ES.

#[cfg(target_os = "android")]
pub mod android_host;

mod backend;
mod capabilities;
pub mod vulkan;
pub mod gles;

pub use backend::{BackendKind, BackendState, GraphicsBackend, GraphicsError, GraphicsInitResult, NativeSurface};
pub use capabilities::GraphicsDeviceInfo;
pub use gles::GlesPath;
pub use vulkan::VulkanPath;

pub fn select_backend(prefer_vulkan: bool, vulkan_available: bool, gles_available: bool) -> Option<BackendKind> {
    if prefer_vulkan && vulkan_available { return Some(BackendKind::Vulkan); }
    if gles_available { return Some(BackendKind::OpenGlEs); }
    if vulkan_available { return Some(BackendKind::Vulkan); }
    None
}

pub fn try_init(kind: BackendKind) -> GraphicsInitResult {
    match kind {
        BackendKind::Vulkan => {
            let mut path = VulkanPath::new();
            let msg = match path.create_device() {
                Ok(()) => "vulkan ready".into(),
                Err(e) => format!("{}", e),
            };
            GraphicsInitResult { backend: kind, success: false, message: msg }
        }
        BackendKind::OpenGlEs => {
            let mut path = GlesPath::new();
            let msg = match path.create_context() {
                Ok(()) => "gles ready".into(),
                Err(e) => format!("{}", e),
            };
            GraphicsInitResult { backend: kind, success: false, message: msg }
        }
    }
}

pub fn openxr_graphics_binding_name(kind: BackendKind) -> &'static str {
    match kind {
        BackendKind::Vulkan => "XR_KHR_vulkan_enable → VkSurfaceKHR(ANativeWindow)",
        BackendKind::OpenGlEs => "XR_KHR_opengl_es_enable → EGLSurface(ANativeWindow)",
    }
}

#[cfg(test)]
mod tests {
    use super::{select_backend, BackendKind};

    #[test]
    fn prefers_vulkan_when_available_and_requested() {
        assert_eq!(select_backend(true, true, true), Some(BackendKind::Vulkan));
    }

    #[test]
    fn falls_back_to_gles_when_vulkan_is_unavailable() {
        assert_eq!(select_backend(true, false, true), Some(BackendKind::OpenGlEs));
    }

    #[test]
    fn selects_available_vulkan_when_gles_is_unavailable() {
        assert_eq!(select_backend(false, true, false), Some(BackendKind::Vulkan));
    }

    #[test]
    fn returns_no_backend_when_device_has_neither_api() {
        assert_eq!(select_backend(true, false, false), None);
    }
}
