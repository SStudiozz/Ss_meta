//! Graphics backends: Vulkan and OpenGL ES selection.
//!
//! **Status:** Architecture and capability selection are implemented.
//! Real device/surface creation and present are **not** implemented in v0.2.

mod backend;
mod capabilities;

pub use backend::{GraphicsBackend, BackendKind, GraphicsError, GraphicsInitResult};
pub use capabilities::GraphicsDeviceInfo;

use backend::BackendKind as _;

pub fn select_backend(prefer_vulkan: bool, vulkan_available: bool, gles_available: bool) -> Option<BackendKind> {
    if prefer_vulkan && vulkan_available {
        return Some(BackendKind::Vulkan);
    }
    if gles_available {
        return Some(BackendKind::OpenGlEs);
    }
    if vulkan_available {
        return Some(BackendKind::Vulkan);
    }
    None
}

pub fn try_init(kind: BackendKind) -> GraphicsInitResult {
    match kind {
        BackendKind::Vulkan => GraphicsInitResult {
            backend: kind,
            success: false,
            message: "Vulkan backend not implemented in VTA 0.2 (selection only)".into(),
        },
        BackendKind::OpenGlEs => GraphicsInitResult {
            backend: kind,
            success: false,
            message: "OpenGL ES backend not implemented in VTA 0.2 (selection only)".into(),
        },
    }
}
