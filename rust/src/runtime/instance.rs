//! Instance lifecycle (OpenXR-inspired, local to VTA).

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_SYSTEM_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone)]
pub struct InstanceCreateInfo {
    pub application_name: String,
    pub application_version: u32,
    pub enable_graphics: bool,
}

impl Default for InstanceCreateInfo {
    fn default() -> Self {
        Self {
            application_name: "SS_META".into(),
            application_version: 1,
            enable_graphics: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Instance {
    pub id: String,
    pub system_id: super::system::SystemId,
    pub application_name: String,
    pub application_version: u32,
    pub graphics_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstanceError {
    AlreadyCreated,
    InvalidName,
}

impl std::fmt::Display for InstanceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InstanceError::AlreadyCreated => write!(f, "instance already created"),
            InstanceError::InvalidName => write!(f, "invalid application name"),
        }
    }
}

impl Instance {
    pub fn create(info: InstanceCreateInfo) -> Result<Self, InstanceError> {
        if info.application_name.trim().is_empty() {
            return Err(InstanceError::InvalidName);
        }
        let n = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let system_id = NEXT_SYSTEM_ID.fetch_add(1, Ordering::Relaxed);
        Ok(Self {
            id: format!("vta-instance-{}", n),
            system_id: super::system::SystemId(system_id),
            application_name: info.application_name,
            application_version: info.application_version,
            graphics_enabled: info.enable_graphics,
        })
    }
}
