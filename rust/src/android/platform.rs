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

    /// SS_META's Android host declares minSdk 21 (Android 5.0).
    pub fn meets_min_api(&self) -> bool {
        self.api_level >= 21
    }
}

#[cfg(test)]
mod tests {
    use super::PlatformInfo;

    #[test]
    fn supports_declared_android_api_floor() {
        assert!(PlatformInfo::from_parts("arm64-v8a", 21, "Generic", "Phone").meets_min_api());
        assert!(PlatformInfo::from_parts("arm64-v8a", 25, "Generic", "Phone").meets_min_api());
        assert!(!PlatformInfo::from_parts("arm64-v8a", 20, "Generic", "Phone").meets_min_api());
    }

    #[test]
    fn accepts_only_packaged_arm_abis() {
        assert!(PlatformInfo::from_parts("arm64-v8a", 34, "Generic", "Phone").is_supported_abi());
        assert!(PlatformInfo::from_parts("armeabi-v7a", 34, "Generic", "Phone").is_supported_abi());
        assert!(!PlatformInfo::from_parts("x86_64", 34, "Generic", "Emulator").is_supported_abi());
    }
}
}
