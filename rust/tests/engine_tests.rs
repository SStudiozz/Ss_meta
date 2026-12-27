use ssmeta_native::graphics::{select_backend, try_init, BackendKind};
use ssmeta_native::input::{
    apply_calibration, normalize_stick, quat_from_rotation_vector, ButtonId, ControlProfile,
    InputState, StickId,
};
use ssmeta_native::meta::{ExtensionRegistry, ExtensionStatus};
use ssmeta_native::runtime::{
    FramePhase, InstanceCreateInfo, InstanceError, SessionState, with_engine,
};
use glam::Quat;
use approx::assert_relative_eq;

#[test]
fn instance_lifecycle() {
    with_engine(|e| {
        e.destroy_instance();
        assert!(e.create_instance(InstanceCreateInfo::default()).is_ok());
        assert!(matches!(
            e.create_instance(InstanceCreateInfo::default()),
            Err(InstanceError::AlreadyCreated)
        ));
        e.destroy_instance();
        assert!(e.instance.is_none());
    });
}

#[test]
fn session_transitions() {
    with_engine(|e| {
        e.destroy_instance();
        e.create_instance(InstanceCreateInfo::default()).unwrap();
        e.begin_session().unwrap();
        let s = e.session.as_mut().unwrap();
        assert_eq!(s.state, SessionState::Ready);
        s.transition(SessionState::Synchronized).unwrap();
        s.transition(SessionState::Visible).unwrap();
        s.transition(SessionState::Focused).unwrap();
        e.end_session();
        assert!(e.session.is_none());
    });
}

#[test]
fn frame_phases() {
    with_engine(|e| {
        e.frame.wait_frame();
        assert_eq!(e.frame.phase, FramePhase::Wait);
        e.frame.begin_frame();
        assert_eq!(e.frame.phase, FramePhase::Begin);
        e.frame.end_frame();
        assert_eq!(e.frame.phase, FramePhase::End);
        assert!(e.frame.frame_index >= 1);
    });
}

#[test]
fn stick_normalization_deadzone() {
    let (x, y) = normalize_stick(5.0, 0.0, 100.0, 0.1);
    assert!(x.abs() < 0.01 && y.abs() < 0.01);
    let (x, y) = normalize_stick(100.0, 0.0, 100.0, 0.0);
    assert_relative_eq!(x, 1.0, epsilon = 1e-5);
    assert_relative_eq!(y, 0.0, epsilon = 1e-5);
}

#[test]
fn buttons_and_sticks_state() {
    let mut s = InputState::new();
    s.set_stick_from_touch(StickId::Left, 50.0, 0.0, 100.0);
    assert!(s.left.x > 0.0);
    s.set_button(ButtonId::A, true);
    assert!(s.is_pressed(ButtonId::A));
    s.release_stick(StickId::Left);
    assert!(!s.left.active);
}

#[test]
fn motion_quat_and_calibration() {
    let q = quat_from_rotation_vector(0.0, 0.0, 0.0, 1.0);
    assert_relative_eq!(q.length(), 1.0, epsilon = 1e-5);
    let head = apply_calibration(q, Quat::IDENTITY, 1.0, 1.0);
    assert!(head.yaw.abs() < 1e-4);
}

#[test]
fn graphics_selection_honest_init() {
    let k = select_backend(true, true, true).unwrap();
    assert_eq!(k, BackendKind::Vulkan);
    let r = try_init(k);
    assert!(!r.success);
}

#[test]
fn extension_registry() {
    let reg = ExtensionRegistry::builtin();
    assert!(reg.find("XR_KHR_vulkan_enable").is_some());
    let meta = reg.find("XR_FB_foveation").unwrap();
    assert_eq!(meta.status, ExtensionStatus::Unsupported);
}

#[test]
fn default_profile_has_two_sticks() {
    let p = ControlProfile::default_flat();
    assert_eq!(p.left_stick.stick, StickId::Left);
    assert_eq!(p.right_stick.stick, StickId::Right);
}

#[test]
fn capabilities_not_system_runtime() {
    with_engine(|e| {
        assert!(!e.capabilities.is_system_openxr_runtime);
    });
}

#[test]
fn runtime_version_matches_cargo_package_version() {
    with_engine(|e| {
        assert!(e.status_summary().contains(&format!("vta={}", env!("CARGO_PKG_VERSION"))));
        assert!(e.init_log.iter().any(|line| {
            line.contains(&format!("VTA engine {} init", env!("CARGO_PKG_VERSION")))
        }));
    });
}


#[test]
fn virtual_device_identity_profiles_are_selectable() {
    use ssmeta_native::meta::{DeviceProfile, VirtualDeviceIdentity};
    for profile in DeviceProfile::all() {
        assert_eq!(DeviceProfile::from_id(profile.id()), Some(*profile));
        let identity = VirtualDeviceIdentity::new(*profile);
        assert_eq!(identity.view_count, 2);
        assert!(identity.summary().contains("scope=local_only"));
        assert_eq!(identity.system_name, profile.display_name());
        assert_eq!(identity.manufacturer, "Meta");
        assert_eq!(identity.model, profile.model_name());
        assert_eq!(identity.product, profile.id());
        assert_eq!(identity.scope, "local_only");
    }
}

#[test]
fn virtual_device_identity_defaults_to_quest3() {
    use ssmeta_native::meta::{DeviceProfile, VirtualDeviceIdentity};
    let identity = VirtualDeviceIdentity::default();
    assert_eq!(identity.profile, DeviceProfile::Quest3);
    assert_eq!(identity.runtime_version, env!("CARGO_PKG_VERSION"));
}


#[test]
fn system_properties_follow_selected_virtual_profile() {
    use ssmeta_native::meta::{DeviceProfile, SystemProperties, VirtualDeviceIdentity};
    for profile in DeviceProfile::all() {
        let identity = VirtualDeviceIdentity::new(*profile);
        let properties = SystemProperties::from(&identity);
        assert_eq!(properties.profile_id, profile.id());
        assert_eq!(properties.system_name, profile.display_name());
        assert_eq!(properties.manufacturer, "Meta");
        assert_eq!(properties.model, profile.model_name());
        assert_eq!(properties.product, profile.id());
        assert_eq!(properties.view_count, 2);
        assert_eq!(properties.identity_scope, "local_only");
        let text = properties.to_text();
        assert!(text.contains(&format!("profile_id={}", profile.id())));
        assert!(text.contains("identity_scope=local_only"));
    }
}


#[test]
fn system_query_requires_active_instance_and_matching_handle() {
    use ssmeta_native::runtime::{SystemId, SystemQueryError, with_engine};
    with_engine(|engine| {
        engine.destroy_instance();
        assert_eq!(engine.get_system_properties(SystemId(1)), Err(SystemQueryError::NoInstance));
        engine.create_instance(InstanceCreateInfo::default()).unwrap();
        let id = engine.active_system_id().unwrap();
        let props = engine.get_system_properties(id).unwrap();
        assert_eq!(props.system_id, id);
        assert_eq!(props.device.profile_id, "quest3");
        assert!(!props.orientation_tracking_supported);
        assert!(!props.position_tracking_supported);
        assert_eq!(
            engine.get_system_properties(SystemId(id.0.wrapping_add(100))),
            Err(SystemQueryError::InvalidSystemId)
        );
        engine.destroy_instance();
        assert_eq!(engine.get_system_properties(id), Err(SystemQueryError::NoInstance));
    });
}
