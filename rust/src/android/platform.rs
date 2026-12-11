#[derive(Debug, Clone, Default)]
pub struct PlatformInfo {
    pub abi: String,
    pub api_level: i32,
    pub manufacturer: String,
    pub model: String,
}

impl PlatformInfo {
    pub fn from_parts(abi: &str, api_level: i32, manufacturer: &str, model: &str) -> Self {
        Self {
            abi: abi.into(),
            api_level,
            manufacturer: manufacturer.into(),
            model: model.into(),
        }
    }

    pub fn is_supported_abi(&self) -> bool {
        matches!(self.abi.as_str(), "arm64-v8a" | "armeabi-v7a")
    }

    pub fn meets_min_api(&self) -> bool {
        self.api_level >= 26
    }
}
