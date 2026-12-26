//! VTA OpenXR-style runtime state machine.
//!
//! This is **not** a system OpenXR runtime discoverable by the Android OpenXR
//! loader. App-local shared libraries are not automatically registered as
//! OpenXR runtimes on Android. See `docs/VTA.md`.

mod instance;
mod session;
mod frame;
mod capabilities;
mod system;

pub use capabilities::{RuntimeCapabilities, GraphicsApiPreference};
pub use frame::{FramePhase, FrameState};
pub use instance::{Instance, InstanceCreateInfo, InstanceError};
pub use session::{Session, SessionState, SessionError};
pub use system::{RuntimeSystemProperties, SystemId, SystemQueryError};

use parking_lot::Mutex;
use once_cell::sync::Lazy;
use crate::meta::{DeviceProfile, SystemProperties, VirtualDeviceIdentity};

static ENGINE: Lazy<Mutex<Option<Engine>>> = Lazy::new(|| Mutex::new(None));

/// Version from Cargo.toml, so runtime diagnostics cannot drift from the crate version.
pub const VTA_VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct Engine {
    pub instance: Option<Instance>,
    pub session: Option<Session>,
    pub frame: FrameState,
    pub capabilities: RuntimeCapabilities,
    pub device_identity: VirtualDeviceIdentity,
    pub init_log: Vec<String>,
}

impl Engine {
    pub fn new() -> Self {
        let caps = RuntimeCapabilities::detect();
        let mut init_log = Vec::new();
        init_log.push(format!(
            "VTA engine {} init; graphics_pref={:?}; openxr_loader_runtime=false",
            VTA_VERSION,
            caps.preferred_graphics
        ));
        init_log.push(
            "NOTE: This library is NOT registered as a system OpenXR runtime. \
             Quest apps that load OpenXR via the Android loader will not find VTA \
             unless a separate runtime package/broker is installed."
                .into(),
        );
        Self {
            instance: None,
            session: None,
            frame: FrameState::default(),
            capabilities: caps,
            device_identity: VirtualDeviceIdentity::default(),
            init_log,
        }
    }

    /// Replace the conservative defaults with Android's detected hardware features.
    pub fn set_detected_capabilities(&mut self, vulkan: bool, gles: bool, motion: bool) {
        self.capabilities = RuntimeCapabilities::from_device_probe(vulkan, gles, motion);
        self.init_log.push(format!(
            "device feature probe: vulkan={} gles={} rotation_vector={}",
            vulkan, gles, motion
        ));
    }

    /// Return a typed snapshot of the selected local virtual system.
    pub fn system_properties(&self) -> SystemProperties {
        SystemProperties::from(&self.device_identity)
    }

    /// Query the system attached to this active instance. Invalid/stale handles fail.
    pub fn get_system_properties(&self, system_id: SystemId) -> Result<RuntimeSystemProperties, SystemQueryError> {
        let instance = self.instance.as_ref().ok_or(SystemQueryError::NoInstance)?;
        if instance.system_id != system_id {
            return Err(SystemQueryError::InvalidSystemId);
        }
        let orientation_tracking_supported =
            crate::input::with_input(|input| input.profile.motion_enabled);
        Ok(RuntimeSystemProperties {
            system_id,
            device: self.system_properties(),
            orientation_tracking_supported,
            position_tracking_supported: false,
        })
    }

    pub fn active_system_id(&self) -> Result<SystemId, SystemQueryError> {
        self.instance.as_ref().map(|instance| instance.system_id).ok_or(SystemQueryError::NoInstance)
    }

    pub fn set_device_profile(&mut self, profile: DeviceProfile) {
        self.device_identity = VirtualDeviceIdentity::new(profile);
        self.init_log.push(format!("virtual device profile selected: {}", profile.id()));
    }

    pub fn create_instance(&mut self, info: InstanceCreateInfo) -> Result<(), InstanceError> {
        if self.instance.is_some() {
            return Err(InstanceError::AlreadyCreated);
        }
        let inst = Instance::create(info)?;
        self.init_log.push(format!("instance created: {}", inst.id));
        self.instance = Some(inst);
        Ok(())
    }

    pub fn destroy_instance(&mut self) {
        self.session = None;
        self.frame = FrameState::default();
        if let Some(i) = self.instance.take() {
            self.init_log.push(format!("instance destroyed: {}", i.id));
        }
    }

    pub fn begin_session(&mut self) -> Result<(), SessionError> {
        let _inst = self.instance.as_ref().ok_or(SessionError::NoInstance)?;
        if self.session.is_some() {
            return Err(SessionError::AlreadyRunning);
        }
        let session = Session::start()?;
        self.init_log.push(format!("session started: {:?}", session.state));
        self.session = Some(session);
        Ok(())
    }

    pub fn end_session(&mut self) {
        if let Some(mut s) = self.session.take() {
            let _ = s.transition(SessionState::Stopping);
            let _ = s.transition(SessionState::Idle);
            self.init_log.push("session ended".into());
        }
        self.frame = FrameState::default();
    }

    pub fn status_summary(&self) -> String {
        let inst = self
            .instance
            .as_ref()
            .map(|i| i.id.as_str())
            .unwrap_or("none");
        let sess = self
            .session
            .as_ref()
            .map(|s| format!("{:?}", s.state))
            .unwrap_or_else(|| "none".into());
        format!(
            "vta={} instance={} session={} frame_phase={:?} gfx={:?} {}",
            VTA_VERSION, inst, sess, self.frame.phase, self.capabilities.preferred_graphics,
            self.device_identity.summary()
        )
    }
}

pub fn with_engine<R>(f: impl FnOnce(&mut Engine) -> R) -> R {
    let mut guard = ENGINE.lock();
    if guard.is_none() {
        *guard = Some(Engine::new());
    }
    f(guard.as_mut().unwrap())
}

pub fn take_init_log() -> Vec<String> {
    with_engine(|e| std::mem::take(&mut e.init_log))
}
