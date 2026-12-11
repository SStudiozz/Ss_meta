//! Meta OpenXR extension registry + phone API mapping.

mod registry;
// Phone sensor/view conversion module is not present yet; do not export a phantom API.
pub mod device_identity;
pub mod system_properties;

pub use device_identity::{DeviceProfile, VirtualDeviceIdentity};
pub use system_properties::SystemProperties;

pub use registry::{ExtensionEntry, ExtensionStatus, ExtensionRegistry};
