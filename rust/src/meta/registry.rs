#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionStatus {
    Implemented,
    Partial,
    Stubbed,
    Unsupported,
}

#[derive(Debug, Clone)]
pub struct ExtensionEntry {
    pub name: &'static str,
    pub version: u32,
    pub status: ExtensionStatus,
    pub required_hardware: &'static str,
    pub dependencies: &'static str,
    pub limitations: &'static str,
}

#[derive(Debug, Clone)]
pub struct ExtensionRegistry {
    entries: Vec<ExtensionEntry>,
}

impl ExtensionRegistry {
    pub fn builtin() -> Self {
        let entries = vec![
            ExtensionEntry {
                name: "XR_KHR_android_create_instance",
                version: 3,
                status: ExtensionStatus::Partial,
                required_hardware: "Android",
                dependencies: "Android VM / Activity context",
                limitations: "Instance create info path prepared; not exported to system loader",
            },
            ExtensionEntry {
                name: "XR_KHR_vulkan_enable",
                version: 1,
                status: ExtensionStatus::Stubbed,
                required_hardware: "Vulkan 1.0+",
                dependencies: "Vulkan loader",
                limitations: "Backend selection only; GPU device creation is not linked",
            },
            ExtensionEntry {
                name: "XR_KHR_opengl_es_enable",
                version: 1,
                status: ExtensionStatus::Stubbed,
                required_hardware: "OpenGL ES 3.0+",
                dependencies: "EGL",
                limitations: "Backend selection only; EGL context creation is not linked",
            },
            ExtensionEntry {
                name: "XR_EXT_hand_tracking",
                version: 4,
                status: ExtensionStatus::Unsupported,
                required_hardware: "Depth/hand cameras or controller",
                dependencies: "Vendor hand tracking",
                limitations: "No hand tracking hardware path on generic phones",
            },
            ExtensionEntry {
                name: "XR_FB_display_refresh_rate",
                version: 1,
                status: ExtensionStatus::Unsupported,
                required_hardware: "Meta runtime",
                dependencies: "Meta OpenXR runtime",
                limitations: "Requires Meta runtime services",
            },
            ExtensionEntry {
                name: "XR_FB_foveation",
                version: 1,
                status: ExtensionStatus::Unsupported,
                required_hardware: "Meta GPU path",
                dependencies: "Meta runtime",
                limitations: "Proprietary foveation control",
            },
            ExtensionEntry {
                name: "XR_META_performance_metrics",
                version: 2,
                status: ExtensionStatus::Unsupported,
                required_hardware: "Meta runtime",
                dependencies: "Meta services",
                limitations: "Not available outside Meta devices/runtime",
            },
            ExtensionEntry {
                name: "XR_KHR_composition_layer_cylinder",
                version: 1,
                status: ExtensionStatus::Stubbed,
                required_hardware: "none",
                dependencies: "compositor",
                limitations: "No compositor implementation yet",
            },
        ];
        Self { entries }
    }

    pub fn all(&self) -> &[ExtensionEntry] {
        &self.entries
    }

    pub fn find(&self, name: &str) -> Option<&ExtensionEntry> {
        self.entries.iter().find(|e| e.name == name)
    }

    pub fn report(&self) -> String {
        let mut lines = Vec::new();
        for e in &self.entries {
            lines.push(format!(
                "{} v{} [{:?}] — {}",
                e.name, e.version, e.status, e.limitations
            ));
        }
        lines.join("\n")
    }
}
