//! Local virtual headset identity used by SS_META's compatibility layer.
//!
//! This profile describes the headset SS_META is attempting to emulate locally.
//! It is not Meta account authentication, server-side device registration,
//! hardware attestation, or proof that a physical Quest is present.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceProfile {
    Quest2,
    QuestPro,
    Quest3,
    Quest3S,
}

impl DeviceProfile {
    pub fn all() -> &'static [DeviceProfile] {
        &[Self::Quest2, Self::QuestPro, Self::Quest3, Self::Quest3S]
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Quest2 => "quest2",
            Self::QuestPro => "quest_pro",
            Self::Quest3 => "quest3",
            Self::Quest3S => "quest3s",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Quest2 => "Meta Quest 2",
            Self::QuestPro => "Meta Quest Pro",
            Self::Quest3 => "Meta Quest 3",
            Self::Quest3S => "Meta Quest 3S",
        }
    }

    /// Marketing model string exposed only by SS_META's local compatibility layer.
    pub fn model_name(self) -> &'static str {
        match self {
            Self::Quest2 => "Oculus Quest 2",
            Self::QuestPro => "Meta Quest Pro",
            Self::Quest3 => "Meta Quest 3",
            Self::Quest3S => "Meta Quest 3S",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::all().iter().copied().find(|profile| profile.id() == id)
    }
}

/// Stable, local device description. Values here are compatibility hints,
/// not credentials and must never be used as fabricated server identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualDeviceIdentity {
    pub profile: DeviceProfile,
    pub manufacturer: String,
    pub model: String,
    pub product: String,
    pub runtime_name: String,
    pub runtime_version: String,
    pub system_name: String,
    pub view_count: u32,
    /// Synthetic descriptor scope. No serial, account ID, or hardware credential is generated.
    pub scope: &'static str,
}

impl VirtualDeviceIdentity {
    pub fn new(profile: DeviceProfile) -> Self {
        Self {
            profile,
            manufacturer: "Meta".into(),
            model: profile.model_name().into(),
            product: profile.id().into(),
            runtime_name: "SS_META VTA".into(),
            runtime_version: env!("CARGO_PKG_VERSION").into(),
            system_name: profile.display_name().into(),
            view_count: 2,
            scope: "local_only",
        }
    }

    pub fn summary(&self) -> String {
        format!(
            "profile={} manufacturer={} model={} product={} system={} runtime={} runtime_version={} views={} scope={}",
            self.profile.id(),
            self.manufacturer,
            self.model,
            self.product,
            self.system_name,
            self.runtime_name,
            self.runtime_version,
            self.view_count,
            self.scope
        )
    }
}

impl Default for VirtualDeviceIdentity {
    fn default() -> Self {
        Self::new(DeviceProfile::Quest2)
    }
}
