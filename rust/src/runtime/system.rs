//! Runtime system handle and validated system-property query.
//!
//! This is an internal OpenXR-shaped API, not an exported OpenXR loader ABI.

use crate::meta::SystemProperties;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SystemId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeSystemProperties {
    pub system_id: SystemId,
    pub device: SystemProperties,
    /// Generic phone mapping currently exposes orientation only when its
    /// motion-input path is active; this descriptor does not claim positional tracking.
    pub orientation_tracking_supported: bool,
    pub position_tracking_supported: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemQueryError {
    NoInstance,
    InvalidSystemId,
}

impl std::fmt::Display for SystemQueryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoInstance => write!(f, "no VTA instance exists"),
            Self::InvalidSystemId => write!(f, "system ID does not belong to the active VTA instance"),
        }
    }
}
