//! Graphics backends: Vulkan and OpenGL ES.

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
