#[derive(Debug, Clone, Default)]
pub struct GraphicsDeviceInfo {
    pub device_name: String,
    pub api_version: String,
    pub supports_vulkan_1_1: bool,
    pub supports_gles_3_0: bool,
    pub max_texture_size: u32,
}

impl GraphicsDeviceInfo {
    pub fn unknown() -> Self {
        Self {
            device_name: "unknown".into(),
            api_version: "n/a".into(),
            supports_vulkan_1_1: false,
            supports_gles_3_0: false,
            max_texture_size: 0,
        }
    }
}
