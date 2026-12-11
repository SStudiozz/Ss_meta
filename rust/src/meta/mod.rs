//! Meta OpenXR extension registry + phone API mapping.

mod registry;
pub mod phone_bridge;

pub use registry::{ExtensionEntry, ExtensionStatus, ExtensionRegistry};
pub use phone_bridge::{feature_map, mapping_report, map_view_configuration, head_orientation_to_view_pose, MetaFeature, PhoneMapping};
