//! Structured, local VTA system properties derived from the selected virtual profile.
//!
//! These values describe SS_META's in-process compatibility target only. They
//! are not Android Build properties, Meta credentials, or server-verified IDs.

use super::VirtualDeviceIdentity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemProperties {
    pub profile_id: String,
    pub system_name: String,
    pub manufacturer: String,
    pub model: String,
    pub product: String,
    pub runtime_name: String,
    pub runtime_version: String,
    pub view_count: u32,
    pub identity_scope: String,
}

impl From<&VirtualDeviceIdentity> for SystemProperties {
    fn from(identity: &VirtualDeviceIdentity) -> Self {
        Self {
            profile_id: identity.profile.id().to_owned(),
            system_name: identity.system_name.clone(),
            manufacturer: identity.manufacturer.clone(),
            model: identity.model.clone(),
            product: identity.product.clone(),
            runtime_name: identity.runtime_name.clone(),
            runtime_version: identity.runtime_version.clone(),
            view_count: identity.view_count,
            identity_scope: identity.scope.to_owned(),
        }
    }
}

impl SystemProperties {
    /// Stable key/value representation for diagnostics and the Java bridge.
    pub fn to_text(&self) -> String {
        format!(
            "profile_id={}\nsystem_name={}\nmanufacturer={}\nmodel={}\nproduct={}\nruntime_name={}\nruntime_version={}\nview_count={}\nidentity_scope={}",
            self.profile_id,
            self.system_name,
            self.manufacturer,
            self.model,
            self.product,
            self.runtime_name,
            self.runtime_version,
            self.view_count,
            self.identity_scope,
        )
    }
}
