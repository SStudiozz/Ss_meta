//! Minimal OpenXR 1.0 C ABI surface for SS_META.
//!
//! This implements instance creation/destruction and the core system query
//! commands using Khronos OpenXR 1.0 structure layouts. It is an app-local ABI
//! prototype: it is NOT yet a loader-discoverable OpenXR runtime. In particular,
//! the graphics limits are zero because no working Android compositor/swapchain
//! path is connected, and tracking is not advertised until the sensor path is
//! implemented end-to-end.
//!
//! The structure field order, sizes and enum values here match the Khronos
//! OpenXR-SDK public header. Keep additions synchronized with that header.

use once_cell::sync::Lazy;
use std::collections::{HashMap, HashSet};
use std::ffi::{c_char, c_void, CStr};
use std::mem::{size_of, transmute_copy};
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use crate::meta::VirtualDeviceIdentity;
use crate::runtime::with_engine;

pub type XrResult = i32;
pub type XrStructureType = i32;
pub type XrFormFactor = i32;
pub type XrBool32 = u32;
pub type XrFlags64 = u64;
pub type XrVersion = u64;
pub type XrSystemId = u64;

pub const XR_SUCCESS: XrResult = 0;
pub const XR_ERROR_VALIDATION_FAILURE: XrResult = -1;
pub const XR_ERROR_SIZE_INSUFFICIENT: XrResult = -11;
pub const XR_ERROR_INITIALIZATION_FAILED: XrResult = -6;
pub const XR_ERROR_API_VERSION_UNSUPPORTED: XrResult = -4;
pub const XR_ERROR_FUNCTION_UNSUPPORTED: XrResult = -7;
pub const XR_ERROR_EXTENSION_NOT_PRESENT: XrResult = -9;
pub const XR_ERROR_HANDLE_INVALID: XrResult = -12;
pub const XR_ERROR_SYSTEM_INVALID: XrResult = -18;
pub const XR_ERROR_FORM_FACTOR_UNSUPPORTED: XrResult = -34;
pub const XR_ERROR_API_LAYER_NOT_PRESENT: XrResult = -36;
pub const XR_ERROR_NAME_INVALID: XrResult = -45;

pub const XR_TYPE_API_LAYER_PROPERTIES: XrStructureType = 1;
pub const XR_TYPE_EXTENSION_PROPERTIES: XrStructureType = 2;
pub const XR_TYPE_INSTANCE_CREATE_INFO: XrStructureType = 3;
pub const XR_TYPE_SYSTEM_GET_INFO: XrStructureType = 4;
pub const XR_TYPE_SYSTEM_PROPERTIES: XrStructureType = 5;
pub const XR_TYPE_GRAPHICS_REQUIREMENTS_OPENGL_ES_KHR: XrStructureType = 1_000_024_002;
pub const XR_TYPE_GRAPHICS_REQUIREMENTS_VULKAN_KHR: XrStructureType = 1_000_090_002;

pub const XR_FORM_FACTOR_HEAD_MOUNTED_DISPLAY: XrFormFactor = 1;
pub const XR_FORM_FACTOR_HANDHELD_DISPLAY: XrFormFactor = 2;

pub const XR_MAX_API_LAYER_NAME_SIZE: usize = 256;
pub const XR_MAX_API_LAYER_DESCRIPTION_SIZE: usize = 256;
pub const XR_MAX_EXTENSION_NAME_SIZE: usize = 128;
pub const XR_MAX_APPLICATION_NAME_SIZE: usize = 128;
pub const XR_MAX_ENGINE_NAME_SIZE: usize = 128;
pub const XR_MAX_SYSTEM_NAME_SIZE: usize = 256;

const XR_API_VERSION_1_0_0: XrVersion = 1u64 << 48;
const XR_NULL_SYSTEM_ID: XrSystemId = 0;
const HANDLE_TOKEN_SEED: u64 = 0x5353_4d45_5441_0001;
const XR_KHR_OPENGL_ES_ENABLE: &str = "XR_KHR_opengl_es_enable";
const XR_KHR_VULKAN_ENABLE: &str = "XR_KHR_vulkan_enable";
const XR_KHR_OPENGL_ES_ENABLE_SPEC_VERSION: u32 = 8;
const XR_KHR_VULKAN_ENABLE_SPEC_VERSION: u32 = 8;
const XR_MAKE_VERSION_3_0_0: XrVersion = 3u64 << 48;
const VK_API_VERSION_1_0: u64 = 1u64 << 22;

#[allow(non_camel_case_types)]
#[repr(C)]
pub struct XrInstance_T {
    _opaque: [u8; 0],
}

pub type XrInstance = *mut XrInstance_T;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XrExtensionProperties {
    pub type_: XrStructureType,
    pub next: *mut c_void,
    pub extension_name: [c_char; XR_MAX_EXTENSION_NAME_SIZE],
    pub extension_version: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XrApiLayerProperties {
    pub type_: XrStructureType,
    pub next: *mut c_void,
    pub layer_name: [c_char; XR_MAX_API_LAYER_NAME_SIZE],
    pub spec_version: XrVersion,
    pub layer_version: u32,
    pub description: [c_char; XR_MAX_API_LAYER_DESCRIPTION_SIZE],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XrApplicationInfo {
    pub application_name: [c_char; XR_MAX_APPLICATION_NAME_SIZE],
    pub application_version: u32,
    pub engine_name: [c_char; XR_MAX_ENGINE_NAME_SIZE],
    pub engine_version: u32,
    pub api_version: XrVersion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XrInstanceCreateInfo {
    pub type_: XrStructureType,
    pub next: *const c_void,
    pub create_flags: XrFlags64,
    pub application_info: XrApplicationInfo,
    pub enabled_api_layer_count: u32,
    pub enabled_api_layer_names: *const *const c_char,
    pub enabled_extension_count: u32,
    pub enabled_extension_names: *const *const c_char,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XrGraphicsRequirementsOpenGLESKHR {
    pub type_: XrStructureType,
    pub next: *mut c_void,
    pub min_api_version_supported: XrVersion,
    pub max_api_version_supported: XrVersion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XrGraphicsRequirementsVulkanKHR {
    pub type_: XrStructureType,
    pub next: *mut c_void,
    pub min_api_version_supported: u64,
    pub max_api_version_supported: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XrSystemGetInfo {
    pub type_: XrStructureType,
    pub next: *const c_void,
    pub form_factor: XrFormFactor,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct XrSystemGraphicsProperties {
    pub max_swapchain_image_height: u32,
    pub max_swapchain_image_width: u32,
    pub max_layer_count: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct XrSystemTrackingProperties {
    pub orientation_tracking: XrBool32,
    pub position_tracking: XrBool32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XrSystemProperties {
    pub type_: XrStructureType,
    pub next: *mut c_void,
    pub system_id: XrSystemId,
    pub vendor_id: u32,
    pub system_name: [c_char; XR_MAX_SYSTEM_NAME_SIZE],
    pub graphics_properties: XrSystemGraphicsProperties,
    pub tracking_properties: XrSystemTrackingProperties,
}

impl Default for XrSystemProperties {
    fn default() -> Self {
        Self {
            type_: XR_TYPE_SYSTEM_PROPERTIES,
            next: ptr::null_mut(),
            system_id: XR_NULL_SYSTEM_ID,
            vendor_id: 0,
            system_name: [0; XR_MAX_SYSTEM_NAME_SIZE],
            graphics_properties: XrSystemGraphicsProperties::default(),
            tracking_properties: XrSystemTrackingProperties::default(),
        }
    }
}

pub type PfnXrVoidFunction = Option<unsafe extern "system" fn()>;

pub type PfnXrGetInstanceProcAddr = unsafe extern "system" fn(
    XrInstance, *const c_char, *mut PfnXrVoidFunction,
) -> XrResult;

pub const XR_LOADER_INTERFACE_STRUCT_LOADER_INFO: i32 = 1;
pub const XR_LOADER_INTERFACE_STRUCT_RUNTIME_REQUEST: i32 = 3;
pub const XR_LOADER_INFO_STRUCT_VERSION: u32 = 1;
pub const XR_RUNTIME_INFO_STRUCT_VERSION: u32 = 1;
pub const XR_CURRENT_LOADER_RUNTIME_VERSION: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XrNegotiateLoaderInfo {
    pub struct_type: i32,
    pub struct_version: u32,
    pub struct_size: usize,
    pub min_interface_version: u32,
    pub max_interface_version: u32,
    pub min_api_version: XrVersion,
    pub max_api_version: XrVersion,
}

#[repr(C)]
pub struct XrNegotiateRuntimeRequest {
    pub struct_type: i32,
    pub struct_version: u32,
    pub struct_size: usize,
    pub runtime_interface_version: u32,
    pub runtime_api_version: XrVersion,
    pub get_instance_proc_addr: PfnXrGetInstanceProcAddr,
}

type PfnXrEnumerateInstanceExtensionProperties = unsafe extern "system" fn(
    *const c_char, u32, *mut u32, *mut XrExtensionProperties,
) -> XrResult;
type PfnXrEnumerateApiLayerProperties =
    unsafe extern "system" fn(u32, *mut u32, *mut XrApiLayerProperties) -> XrResult;
type PfnXrCreateInstance =
    unsafe extern "system" fn(*const XrInstanceCreateInfo, *mut XrInstance) -> XrResult;
type PfnXrDestroyInstance = unsafe extern "system" fn(XrInstance) -> XrResult;
type PfnXrGetSystem =
    unsafe extern "system" fn(XrInstance, *const XrSystemGetInfo, *mut XrSystemId) -> XrResult;
type PfnXrGetSystemProperties =
    unsafe extern "system" fn(XrInstance, XrSystemId, *mut XrSystemProperties) -> XrResult;
type PfnXrGetOpenGLESGraphicsRequirementsKHR = unsafe extern "system" fn(
    XrInstance, XrSystemId, *mut XrGraphicsRequirementsOpenGLESKHR,
) -> XrResult;
type PfnXrGetVulkanGraphicsRequirementsKHR = unsafe extern "system" fn(
    XrInstance, XrSystemId, *mut XrGraphicsRequirementsVulkanKHR,
) -> XrResult;
type PfnXrGetVulkanInstanceExtensionsKHR = unsafe extern "system" fn(
    XrInstance, XrSystemId, u32, *mut u32, *mut c_char,
) -> XrResult;
type PfnXrGetVulkanDeviceExtensionsKHR = unsafe extern "system" fn(
    XrInstance, XrSystemId, u32, *mut u32, *mut c_char,
) -> XrResult;
type PfnXrGetVulkanGraphicsDeviceKHR = unsafe extern "system" fn(
    XrInstance, XrSystemId, *mut c_void, *mut *mut c_void,
) -> XrResult;

struct HandleStorage {
    _token: u64,
}

struct InstanceContext {
    _storage: Box<HandleStorage>,
    system_id: XrSystemId,
    identity: VirtualDeviceIdentity,
    enabled_extensions: HashSet<String>,
}

static NEXT_SYSTEM_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_HANDLE_TOKEN: AtomicU64 = AtomicU64::new(HANDLE_TOKEN_SEED);
static INSTANCES: Lazy<Mutex<HashMap<usize, InstanceContext>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

fn instances() -> std::sync::MutexGuard<'static, HashMap<usize, InstanceContext>> {
    INSTANCES.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn copy_c_string<const N: usize>(destination: &mut [c_char; N], value: &str) {
    destination.fill(0);
    for (index, byte) in value.as_bytes().iter().take(N.saturating_sub(1)).enumerate() {
        destination[index] = *byte as c_char;
    }
}

fn valid_fixed_string(value: &[c_char]) -> bool {
    value.iter().any(|byte| *byte == 0) && value.first().copied().unwrap_or(0) != 0
}

fn make_proc<T: Copy>(function: T) -> PfnXrVoidFunction {
    assert_eq!(size_of::<T>(), size_of::<PfnXrVoidFunction>());
    // OpenXR's PFN_xrVoidFunction is a generic function pointer. All returned
    // values here are actual function pointers with the platform OpenXR ABI.
    unsafe { transmute_copy(&function) }
}

fn valid_instance(instance: XrInstance) -> bool {
    !instance.is_null() && instances().contains_key(&(instance as usize))
}

fn extension_supported(name: &str, vulkan: bool, gles: bool) -> bool {
    match name {
        XR_KHR_VULKAN_ENABLE => vulkan,
        XR_KHR_OPENGL_ES_ENABLE => gles,
        _ => false,
    }
}

fn device_graphics_support() -> (bool, bool) {
    with_engine(|engine| (
        engine.capabilities.supports_vulkan,
        engine.capabilities.supports_gles,
    ))
}

fn instance_has_extension(instance: XrInstance, extension: &str) -> bool {
    instances()
        .get(&(instance as usize))
        .map(|context| context.enabled_extensions.contains(extension))
        .unwrap_or(false)
}

/// Loader/runtime interface negotiation (OpenXR loader interface v1).
/// The loader calls this exported symbol before resolving the remaining commands.
#[no_mangle]
pub unsafe extern "system" fn xrNegotiateLoaderRuntimeInterface(
    loader_info: *const XrNegotiateLoaderInfo,
    runtime_request: *mut XrNegotiateRuntimeRequest,
) -> XrResult {
    if loader_info.is_null() || runtime_request.is_null() {
        return XR_ERROR_INITIALIZATION_FAILED;
    }
    let loader = &*loader_info;
    let request = &mut *runtime_request;
    if loader.struct_type != XR_LOADER_INTERFACE_STRUCT_LOADER_INFO
        || loader.struct_version != XR_LOADER_INFO_STRUCT_VERSION
        || loader.struct_size != size_of::<XrNegotiateLoaderInfo>()
        || request.struct_type != XR_LOADER_INTERFACE_STRUCT_RUNTIME_REQUEST
        || request.struct_version != XR_RUNTIME_INFO_STRUCT_VERSION
        || request.struct_size != size_of::<XrNegotiateRuntimeRequest>()
    {
        return XR_ERROR_INITIALIZATION_FAILED;
    }
    if loader.min_interface_version > XR_CURRENT_LOADER_RUNTIME_VERSION
        || loader.max_interface_version < XR_CURRENT_LOADER_RUNTIME_VERSION
    {
        return XR_ERROR_INITIALIZATION_FAILED;
    }

    // This ABI currently implements OpenXR 1.0 only. Compare major/minor;
    // the OpenXR loader negotiation contract ignores patch versions.
    let version_pair = |version: XrVersion| (version >> 48, (version >> 32) & 0xffff);
    let supported = (1u64, 0u64);
    if version_pair(loader.min_api_version) > supported
        || version_pair(loader.max_api_version) < supported
    {
        return XR_ERROR_INITIALIZATION_FAILED;
    }

    request.runtime_interface_version = XR_CURRENT_LOADER_RUNTIME_VERSION;
    request.runtime_api_version = XR_API_VERSION_1_0_0;
    request.get_instance_proc_addr = xrGetInstanceProcAddr;
    XR_SUCCESS
}

/// Enumerates the graphics API extensions whose Android hardware feature probes passed.
#[no_mangle]
pub unsafe extern "system" fn xrEnumerateInstanceExtensionProperties(
    layer_name: *const c_char,
    property_capacity_input: u32,
    property_count_output: *mut u32,
    properties: *mut XrExtensionProperties,
) -> XrResult {
    if property_count_output.is_null() { return XR_ERROR_VALIDATION_FAILURE; }
    *property_count_output = 0;
    if !layer_name.is_null() {
        if !CStr::from_ptr(layer_name).to_bytes().is_empty() {
            return XR_ERROR_API_LAYER_NOT_PRESENT;
        }
    }
    if property_capacity_input > 0 && properties.is_null() {
        return XR_ERROR_VALIDATION_FAILURE;
    }
    let (vulkan, gles) = device_graphics_support();
    let mut supported: Vec<(&str, u32)> = Vec::new();
    if gles { supported.push((XR_KHR_OPENGL_ES_ENABLE, XR_KHR_OPENGL_ES_ENABLE_SPEC_VERSION)); }
    if vulkan { supported.push((XR_KHR_VULKAN_ENABLE, XR_KHR_VULKAN_ENABLE_SPEC_VERSION)); }
    *property_count_output = supported.len() as u32;
    if property_capacity_input < supported.len() as u32 {
        return if property_capacity_input == 0 { XR_SUCCESS } else { XR_ERROR_SIZE_INSUFFICIENT };
    }
    for (index, (name, version)) in supported.iter().enumerate() {
        let output = &mut *properties.add(index);
        if output.type_ != XR_TYPE_EXTENSION_PROPERTIES || !output.next.is_null() {
            return XR_ERROR_VALIDATION_FAILURE;
        }
        copy_c_string(&mut output.extension_name, name);
        output.extension_version = *version;
    }
    XR_SUCCESS
}

/// Enumerates API layers. SS_META currently exposes no optional API layers.
#[no_mangle]
pub unsafe extern "system" fn xrEnumerateApiLayerProperties(
    property_capacity_input: u32,
    property_count_output: *mut u32,
    properties: *mut XrApiLayerProperties,
) -> XrResult {
    if property_count_output.is_null() { return XR_ERROR_VALIDATION_FAILURE; }
    *property_count_output = 0;
    if property_capacity_input > 0 && properties.is_null() {
        return XR_ERROR_VALIDATION_FAILURE;
    }
    XR_SUCCESS
}

/// Creates an app-local VTA instance and records enabled graphics extensions.
#[export_name = "vta_xrCreateInstance"]
pub unsafe extern "system" fn xrCreateInstance(
    create_info: *const XrInstanceCreateInfo,
    instance_out: *mut XrInstance,
) -> XrResult {
    if create_info.is_null() || instance_out.is_null() {
        return XR_ERROR_VALIDATION_FAILURE;
    }
    *instance_out = ptr::null_mut();

    let info = &*create_info;
    if info.type_ != XR_TYPE_INSTANCE_CREATE_INFO
        || !info.next.is_null()
        || info.create_flags != 0
        || !valid_fixed_string(&info.application_info.application_name)
    {
        return XR_ERROR_VALIDATION_FAILURE;
    }
    let requested_api_version = info.application_info.api_version;
    let requested_major = requested_api_version >> 48;
    let requested_minor = (requested_api_version >> 32) & 0xffff;
    if requested_api_version == 0 || requested_major != 1 || requested_minor != 0 {
        return XR_ERROR_API_VERSION_UNSUPPORTED;
    }
    if info.enabled_api_layer_count > 0 {
        if info.enabled_api_layer_names.is_null() {
            return XR_ERROR_VALIDATION_FAILURE;
        }
        return XR_ERROR_API_LAYER_NOT_PRESENT;
    }
    let (vulkan_supported, gles_supported) = device_graphics_support();
    let mut enabled_extensions = HashSet::new();
    if info.enabled_extension_count > 0 {
        if info.enabled_extension_names.is_null() {
            return XR_ERROR_VALIDATION_FAILURE;
        }
        for index in 0..info.enabled_extension_count as usize {
            let extension_ptr = *info.enabled_extension_names.add(index);
            if extension_ptr.is_null() { return XR_ERROR_VALIDATION_FAILURE; }
            let extension = match CStr::from_ptr(extension_ptr).to_str() {
                Ok(value) => value,
                Err(_) => return XR_ERROR_EXTENSION_NOT_PRESENT,
            };
            if !extension_supported(extension, vulkan_supported, gles_supported) {
                return XR_ERROR_EXTENSION_NOT_PRESENT;
            }
            if !enabled_extensions.insert(extension.to_owned()) {
                return XR_ERROR_VALIDATION_FAILURE;
            }
        }
    }

    let identity = with_engine(|engine| engine.device_identity.clone());
    let system_id = NEXT_SYSTEM_ID.fetch_add(1, Ordering::Relaxed);
    if system_id == XR_NULL_SYSTEM_ID {
        return XR_ERROR_VALIDATION_FAILURE;
    }

    let storage = Box::new(HandleStorage {
        _token: NEXT_HANDLE_TOKEN.fetch_add(1, Ordering::Relaxed),
    });
    let handle = (&*storage as *const HandleStorage).cast_mut().cast::<XrInstance_T>();
    let mut registry = instances();
    registry.insert(
        handle as usize,
        InstanceContext {
            _storage: storage,
            system_id,
            identity,
            enabled_extensions,
        },
    );
    *instance_out = handle;
    XR_SUCCESS
}

/// Destroys an instance handle created by xrCreateInstance.
#[export_name = "vta_xrDestroyInstance"]
pub unsafe extern "system" fn xrDestroyInstance(instance: XrInstance) -> XrResult {
    if instance.is_null() {
        return XR_ERROR_HANDLE_INVALID;
    }
    if instances().remove(&(instance as usize)).is_some() {
        XR_SUCCESS
    } else {
        XR_ERROR_HANDLE_INVALID
    }
}

/// Returns the local HMD system identifier for a valid instance.
#[export_name = "vta_xrGetSystem"]
pub unsafe extern "system" fn xrGetSystem(
    instance: XrInstance,
    get_info: *const XrSystemGetInfo,
    system_id_out: *mut XrSystemId,
) -> XrResult {
    if get_info.is_null() || system_id_out.is_null() {
        return XR_ERROR_VALIDATION_FAILURE;
    }
    *system_id_out = XR_NULL_SYSTEM_ID;
    if instance.is_null() {
        return XR_ERROR_HANDLE_INVALID;
    }

    let info = &*get_info;
    if info.type_ != XR_TYPE_SYSTEM_GET_INFO || !info.next.is_null() {
        return XR_ERROR_VALIDATION_FAILURE;
    }
    if info.form_factor != XR_FORM_FACTOR_HEAD_MOUNTED_DISPLAY {
        return XR_ERROR_FORM_FACTOR_UNSUPPORTED;
    }

    let registry = instances();
    match registry.get(&(instance as usize)) {
        Some(context) => {
            *system_id_out = context.system_id;
            XR_SUCCESS
        }
        None => XR_ERROR_HANDLE_INVALID,
    }
}

/// Returns properties for the system identifier obtained from this instance.
/// Graphics and tracking limits remain zero until those paths are implemented;
/// the function deliberately does not invent compositor or sensor capability.
#[export_name = "vta_xrGetSystemProperties"]
pub unsafe extern "system" fn xrGetSystemProperties(
    instance: XrInstance,
    system_id: XrSystemId,
    properties: *mut XrSystemProperties,
) -> XrResult {
    if properties.is_null() {
        return XR_ERROR_VALIDATION_FAILURE;
    }
    if instance.is_null() {
        return XR_ERROR_HANDLE_INVALID;
    }

    let output = &mut *properties;
    if output.type_ != XR_TYPE_SYSTEM_PROPERTIES || !output.next.is_null() {
        return XR_ERROR_VALIDATION_FAILURE;
    }

    let registry = instances();
    let context = match registry.get(&(instance as usize)) {
        Some(context) => context,
        None => return XR_ERROR_HANDLE_INVALID,
    };
    if system_id == XR_NULL_SYSTEM_ID || context.system_id != system_id {
        return XR_ERROR_SYSTEM_INVALID;
    }

    output.system_id = context.system_id;
    // 0 means SS_META has not assigned or claimed an OpenXR vendor identifier.
    output.vendor_id = 0;
    copy_c_string(&mut output.system_name, &context.identity.system_name);
    output.graphics_properties = XrSystemGraphicsProperties::default();
    output.tracking_properties = XrSystemTrackingProperties::default();
    XR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn xrGetOpenGLESGraphicsRequirementsKHR(
    instance: XrInstance,
    system_id: XrSystemId,
    requirements: *mut XrGraphicsRequirementsOpenGLESKHR,
) -> XrResult {
    if requirements.is_null() { return XR_ERROR_VALIDATION_FAILURE; }
    if instance.is_null() { return XR_ERROR_HANDLE_INVALID; }
    let output = &mut *requirements;
    if output.type_ != XR_TYPE_GRAPHICS_REQUIREMENTS_OPENGL_ES_KHR || !output.next.is_null() {
        return XR_ERROR_VALIDATION_FAILURE;
    }
    if !instance_has_extension(instance, XR_KHR_OPENGL_ES_ENABLE) {
        return XR_ERROR_FUNCTION_UNSUPPORTED;
    }
    let registry = instances();
    let context = match registry.get(&(instance as usize)) {
        Some(context) => context,
        None => return XR_ERROR_HANDLE_INVALID,
    };
    if system_id == XR_NULL_SYSTEM_ID || context.system_id != system_id {
        return XR_ERROR_SYSTEM_INVALID;
    }
    output.min_api_version_supported = XR_MAKE_VERSION_3_0_0;
    output.max_api_version_supported = XR_MAKE_VERSION_3_0_0;
    XR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn xrGetVulkanGraphicsRequirementsKHR(
    instance: XrInstance,
    system_id: XrSystemId,
    requirements: *mut XrGraphicsRequirementsVulkanKHR,
) -> XrResult {
    if requirements.is_null() { return XR_ERROR_VALIDATION_FAILURE; }
    if instance.is_null() { return XR_ERROR_HANDLE_INVALID; }
    let output = &mut *requirements;
    if output.type_ != XR_TYPE_GRAPHICS_REQUIREMENTS_VULKAN_KHR || !output.next.is_null() {
        return XR_ERROR_VALIDATION_FAILURE;
    }
    if !instance_has_extension(instance, XR_KHR_VULKAN_ENABLE) {
        return XR_ERROR_FUNCTION_UNSUPPORTED;
    }
    let registry = instances();
    let context = match registry.get(&(instance as usize)) {
        Some(context) => context,
        None => return XR_ERROR_HANDLE_INVALID,
    };
    if system_id == XR_NULL_SYSTEM_ID || context.system_id != system_id {
        return XR_ERROR_SYSTEM_INVALID;
    }
    output.min_api_version_supported = VK_API_VERSION_1_0;
    output.max_api_version_supported = VK_API_VERSION_1_0;
    XR_SUCCESS
}

/// The current runtime has no compositor-owned Vulkan interop requirements.
unsafe fn write_empty_extension_string(
    capacity: u32,
    count_out: *mut u32,
    buffer: *mut c_char,
) -> XrResult {
    if count_out.is_null() { return XR_ERROR_VALIDATION_FAILURE; }
    *count_out = 1; // The empty string still requires its terminating NUL.
    if capacity == 0 { return XR_SUCCESS; }
    if buffer.is_null() { return XR_ERROR_VALIDATION_FAILURE; }
    if capacity < 1 { return XR_ERROR_SIZE_INSUFFICIENT; }
    *buffer = 0;
    XR_SUCCESS
}

#[no_mangle]
pub unsafe extern "system" fn xrGetVulkanInstanceExtensionsKHR(
    instance: XrInstance,
    system_id: XrSystemId,
    buffer_capacity_input: u32,
    buffer_count_output: *mut u32,
    buffer: *mut c_char,
) -> XrResult {
    if !validate_vulkan_instance(instance, system_id) { return XR_ERROR_HANDLE_INVALID; }
    write_empty_extension_string(buffer_capacity_input, buffer_count_output, buffer)
}

#[no_mangle]
pub unsafe extern "system" fn xrGetVulkanDeviceExtensionsKHR(
    instance: XrInstance,
    system_id: XrSystemId,
    buffer_capacity_input: u32,
    buffer_count_output: *mut u32,
    buffer: *mut c_char,
) -> XrResult {
    if !validate_vulkan_instance(instance, system_id) { return XR_ERROR_HANDLE_INVALID; }
    write_empty_extension_string(buffer_capacity_input, buffer_count_output, buffer)
}

fn validate_vulkan_instance(instance: XrInstance, system_id: XrSystemId) -> bool {
    if instance.is_null() || !instance_has_extension(instance, XR_KHR_VULKAN_ENABLE) {
        return false;
    }
    instances().get(&(instance as usize))
        .map(|context| context.system_id == system_id && system_id != XR_NULL_SYSTEM_ID)
        .unwrap_or(false)
}

#[cfg(target_os = "android")]
#[link(name = "dl")]
extern "C" {
    fn dlopen(filename: *const c_char, flags: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

#[cfg(target_os = "android")]
fn enumerate_first_vulkan_physical_device(vk_instance: *mut c_void) -> Result<*mut c_void, ()> {
    use std::ffi::CString;
    use std::mem::transmute_copy;

    type VkVoidFunction = Option<unsafe extern "system" fn()>;
    type VkGetInstanceProcAddr = unsafe extern "system" fn(
        *mut c_void, *const c_char,
    ) -> VkVoidFunction;
    type VkEnumeratePhysicalDevices = unsafe extern "system" fn(
        *mut c_void, *mut u32, *mut *mut c_void,
    ) -> i32;

    static VULKAN_LIBRARY: Lazy<usize> = Lazy::new(|| unsafe {
        let library = CString::new("libvulkan.so").unwrap();
        dlopen(library.as_ptr(), 2) as usize // RTLD_NOW; keep loaded for process lifetime.
    });
    let library = *VULKAN_LIBRARY as *mut c_void;
    if library.is_null() || vk_instance.is_null() { return Err(()); }

    let symbol = CString::new("vkGetInstanceProcAddr").unwrap();
    let get_proc_raw = unsafe { dlsym(library, symbol.as_ptr()) };
    if get_proc_raw.is_null() { return Err(()); }
    let get_proc: VkGetInstanceProcAddr = unsafe { transmute_copy(&get_proc_raw) };
    let enumerate_name = CString::new("vkEnumeratePhysicalDevices").unwrap();
    let enumerate_raw = unsafe { get_proc(vk_instance, enumerate_name.as_ptr()) };
    let enumerate_raw = match enumerate_raw { Some(value) => value, None => return Err(()) };
    let enumerate: VkEnumeratePhysicalDevices = unsafe { transmute_copy(&enumerate_raw) };

    let mut count = 0u32;
    if unsafe { enumerate(vk_instance, &mut count, ptr::null_mut()) } != 0 || count == 0 {
        return Err(());
    }
    let mut devices = vec![ptr::null_mut(); count as usize];
    let result = unsafe { enumerate(vk_instance, &mut count, devices.as_mut_ptr()) };
    if result != 0 || count == 0 { return Err(()); }
    Ok(devices[0])
}

#[cfg(not(target_os = "android"))]
fn enumerate_first_vulkan_physical_device(_vk_instance: *mut c_void) -> Result<*mut c_void, ()> {
    Err(())
}

#[no_mangle]
pub unsafe extern "system" fn xrGetVulkanGraphicsDeviceKHR(
    instance: XrInstance,
    system_id: XrSystemId,
    vk_instance: *mut c_void,
    physical_device_out: *mut *mut c_void,
) -> XrResult {
    if physical_device_out.is_null() { return XR_ERROR_VALIDATION_FAILURE; }
    *physical_device_out = ptr::null_mut();
    if vk_instance.is_null() { return XR_ERROR_VALIDATION_FAILURE; }
    if !validate_vulkan_instance(instance, system_id) { return XR_ERROR_HANDLE_INVALID; }
    match enumerate_first_vulkan_physical_device(vk_instance) {
        Ok(device) if !device.is_null() => {
            *physical_device_out = device;
            XR_SUCCESS
        }
        _ => XR_ERROR_INITIALIZATION_FAILED,
    }
}

/// Resolves the subset of core commands and enabled graphics-extension commands exported by this ABI.
#[export_name = "vta_xrGetInstanceProcAddr"]
pub unsafe extern "system" fn xrGetInstanceProcAddr(
    instance: XrInstance,
    name: *const c_char,
    function_out: *mut PfnXrVoidFunction,
) -> XrResult {
    if name.is_null() || function_out.is_null() {
        return XR_ERROR_VALIDATION_FAILURE;
    }
    *function_out = None;
    if !instance.is_null() && !valid_instance(instance) {
        return XR_ERROR_HANDLE_INVALID;
    }

    let command = CStr::from_ptr(name).to_bytes();
    // OpenXR permits a null instance only for global initialization functions.
    // This subset implements xrCreateInstance but not instance enumeration.
    if instance.is_null()
        && command != b"xrCreateInstance"
        && command != b"xrEnumerateInstanceExtensionProperties"
        && command != b"xrEnumerateApiLayerProperties"
    {
        return XR_ERROR_HANDLE_INVALID;
    }
    let function = match command {
        b"xrGetInstanceProcAddr" => make_proc(xrGetInstanceProcAddr as PfnXrGetInstanceProcAddr),
        b"xrEnumerateInstanceExtensionProperties" => make_proc(
            xrEnumerateInstanceExtensionProperties as PfnXrEnumerateInstanceExtensionProperties,
        ),
        b"xrEnumerateApiLayerProperties" => make_proc(
            xrEnumerateApiLayerProperties as PfnXrEnumerateApiLayerProperties,
        ),
        b"xrCreateInstance" => make_proc(xrCreateInstance as PfnXrCreateInstance),
        b"xrDestroyInstance" => make_proc(xrDestroyInstance as PfnXrDestroyInstance),
        b"xrGetSystem" => make_proc(xrGetSystem as PfnXrGetSystem),
        b"xrGetSystemProperties" => make_proc(xrGetSystemProperties as PfnXrGetSystemProperties),
        b"xrGetOpenGLESGraphicsRequirementsKHR" if instance_has_extension(instance, XR_KHR_OPENGL_ES_ENABLE) => make_proc(
            xrGetOpenGLESGraphicsRequirementsKHR as PfnXrGetOpenGLESGraphicsRequirementsKHR,
        ),
        b"xrGetVulkanGraphicsRequirementsKHR" if instance_has_extension(instance, XR_KHR_VULKAN_ENABLE) => make_proc(
            xrGetVulkanGraphicsRequirementsKHR as PfnXrGetVulkanGraphicsRequirementsKHR,
        ),
        b"xrGetVulkanInstanceExtensionsKHR" if instance_has_extension(instance, XR_KHR_VULKAN_ENABLE) => make_proc(
            xrGetVulkanInstanceExtensionsKHR as PfnXrGetVulkanInstanceExtensionsKHR,
        ),
        b"xrGetVulkanDeviceExtensionsKHR" if instance_has_extension(instance, XR_KHR_VULKAN_ENABLE) => make_proc(
            xrGetVulkanDeviceExtensionsKHR as PfnXrGetVulkanDeviceExtensionsKHR,
        ),
        b"xrGetVulkanGraphicsDeviceKHR" if instance_has_extension(instance, XR_KHR_VULKAN_ENABLE) => make_proc(
            xrGetVulkanGraphicsDeviceKHR as PfnXrGetVulkanGraphicsDeviceKHR,
        ),
        _ => return XR_ERROR_FUNCTION_UNSUPPORTED,
    };
    *function_out = function;
    XR_SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed<const N: usize>(text: &str) -> [c_char; N] {
        let mut bytes = [0; N];
        for (index, byte) in text.as_bytes().iter().take(N - 1).enumerate() {
            bytes[index] = *byte as c_char;
        }
        bytes
    }

    fn create_info() -> XrInstanceCreateInfo {
        XrInstanceCreateInfo {
            type_: XR_TYPE_INSTANCE_CREATE_INFO,
            next: ptr::null(),
            create_flags: 0,
            application_info: XrApplicationInfo {
                application_name: fixed("SS_META ABI test"),
                application_version: 1,
                engine_name: fixed("VTA"),
                engine_version: 1,
                api_version: XR_API_VERSION_1_0_0,
            },
            enabled_api_layer_count: 0,
            enabled_api_layer_names: ptr::null(),
            enabled_extension_count: 0,
            enabled_extension_names: ptr::null(),
        }
    }

    #[test]
    fn graphics_extension_support_tracks_detected_device_features() {
        assert!(extension_supported(XR_KHR_VULKAN_ENABLE, true, false));
        assert!(!extension_supported(XR_KHR_VULKAN_ENABLE, false, true));
        assert!(extension_supported(XR_KHR_OPENGL_ES_ENABLE, false, true));
        assert!(!extension_supported(XR_KHR_OPENGL_ES_ENABLE, true, false));
        assert!(!extension_supported("XR_KHR_unknown_graphics", true, true));
    }

    #[test]
    fn empty_vulkan_extension_lists_follow_openxr_buffer_count_rules() {
        unsafe {
            let mut count = 0u32;
            assert_eq!(
                write_empty_extension_string(0, &mut count, ptr::null_mut()),
                XR_SUCCESS
            );
            assert_eq!(count, 1);

            let mut buffer = [99 as c_char; 1];
            assert_eq!(
                write_empty_extension_string(1, &mut count, buffer.as_mut_ptr()),
                XR_SUCCESS
            );
            assert_eq!(count, 1);
            assert_eq!(buffer[0], 0);

            assert_eq!(
                write_empty_extension_string(1, &mut count, ptr::null_mut()),
                XR_ERROR_VALIDATION_FAILURE
            );
            assert_eq!(
                write_empty_extension_string(0, ptr::null_mut(), ptr::null_mut()),
                XR_ERROR_VALIDATION_FAILURE
            );
        }
    }

    #[test]
    fn graphics_requirement_structures_match_openxr_pointer_layout() {
        let pointer_size = size_of::<*const c_void>();
        // type + ABI alignment padding + next pointer + two 64-bit versions.
        assert_eq!(size_of::<XrGraphicsRequirementsOpenGLESKHR>(), 24 + pointer_size);
        assert_eq!(size_of::<XrGraphicsRequirementsVulkanKHR>(), 24 + pointer_size);
        assert_eq!(XR_TYPE_GRAPHICS_REQUIREMENTS_OPENGL_ES_KHR, 1_000_024_002);
        assert_eq!(XR_TYPE_GRAPHICS_REQUIREMENTS_VULKAN_KHR, 1_000_090_002);
    }

    #[test]
    fn global_enumeration_reports_only_available_extensions_and_no_api_layers() {
        unsafe {
            let mut extension_count = 99;
            assert_eq!(xrEnumerateInstanceExtensionProperties(ptr::null(), 0, &mut extension_count, ptr::null_mut()), XR_SUCCESS);
            assert_eq!(extension_count, 0);
            let mut layer_count = 99;
            assert_eq!(xrEnumerateApiLayerProperties(0, &mut layer_count, ptr::null_mut()), XR_SUCCESS);
            assert_eq!(layer_count, 0);
            assert_eq!(xrEnumerateApiLayerProperties(1, &mut layer_count, ptr::null_mut()), XR_ERROR_VALIDATION_FAILURE);
            assert_eq!(xrEnumerateInstanceExtensionProperties(ptr::null(), 1, &mut extension_count, ptr::null_mut()), XR_ERROR_VALIDATION_FAILURE);
            let missing = std::ffi::CString::new("not-a-layer").unwrap();
            assert_eq!(xrEnumerateInstanceExtensionProperties(missing.as_ptr(), 0, &mut extension_count, ptr::null_mut()), XR_ERROR_API_LAYER_NOT_PRESENT);
        }
    }

    #[test]
    fn openxr_global_commands_are_resolvable_without_an_instance() {
        unsafe {
            for command in ["xrCreateInstance", "xrEnumerateInstanceExtensionProperties", "xrEnumerateApiLayerProperties"] {
                let name = std::ffi::CString::new(command).unwrap();
                let mut function: PfnXrVoidFunction = None;
                assert_eq!(xrGetInstanceProcAddr(ptr::null_mut(), name.as_ptr(), &mut function), XR_SUCCESS);
                assert!(function.is_some());
            }
        }
    }

    #[test]
    fn openxr_core_system_query_uses_c_layout_and_validates_handles() {
        assert_eq!(
            size_of::<XrSystemGetInfo>(),
            if cfg!(target_pointer_width = "64") { 24 } else { 12 }
        );
        assert_eq!(
            size_of::<XrSystemProperties>(),
            if cfg!(target_pointer_width = "64") { 304 } else { 296 }
        );
        assert_eq!(size_of::<XrSystemGraphicsProperties>(), 12);
        assert_eq!(size_of::<XrSystemTrackingProperties>(), 8);
        assert_eq!(XR_MAX_SYSTEM_NAME_SIZE, 256);

        let create = create_info();
        let mut instance = ptr::null_mut();
        unsafe {
            assert_eq!(xrCreateInstance(&create, &mut instance), XR_SUCCESS);
            assert!(!instance.is_null());

            let get_info = XrSystemGetInfo {
                type_: XR_TYPE_SYSTEM_GET_INFO,
                next: ptr::null(),
                form_factor: XR_FORM_FACTOR_HEAD_MOUNTED_DISPLAY,
            };
            let mut system_id = XR_NULL_SYSTEM_ID;
            assert_eq!(xrGetSystem(instance, &get_info, &mut system_id), XR_SUCCESS);
            assert_ne!(system_id, XR_NULL_SYSTEM_ID);

            let mut properties = XrSystemProperties::default();
            assert_eq!(
                xrGetSystemProperties(instance, system_id, &mut properties),
                XR_SUCCESS
            );
            assert_eq!(properties.system_id, system_id);
            assert_eq!(
                CStr::from_ptr(properties.system_name.as_ptr()).to_str().unwrap(),
                "Meta Quest 3"
            );
            assert_eq!(properties.vendor_id, 0);
            assert_eq!(properties.graphics_properties.max_layer_count, 0);
            assert_eq!(properties.tracking_properties.orientation_tracking, 0);
            assert_eq!(
                xrGetSystemProperties(instance, system_id.wrapping_add(99), &mut properties),
                XR_ERROR_SYSTEM_INVALID
            );

            let handheld = XrSystemGetInfo {
                type_: XR_TYPE_SYSTEM_GET_INFO,
                next: ptr::null(),
                form_factor: XR_FORM_FACTOR_HANDHELD_DISPLAY,
            };
            assert_eq!(
                xrGetSystem(instance, &handheld, &mut system_id),
                XR_ERROR_FORM_FACTOR_UNSUPPORTED
            );

            let proc_name = CStr::from_bytes_with_nul(b"xrGetSystem\0").unwrap();
            let mut proc: PfnXrVoidFunction = None;
            assert_eq!(
                xrGetInstanceProcAddr(instance, proc_name.as_ptr(), &mut proc),
                XR_SUCCESS
            );
            assert!(proc.is_some());

            assert_eq!(xrDestroyInstance(instance), XR_SUCCESS);
            assert_eq!(xrDestroyInstance(instance), XR_ERROR_HANDLE_INVALID);
            assert_eq!(xrGetSystem(instance, &get_info, &mut system_id), XR_ERROR_HANDLE_INVALID);
            assert_eq!(
                xrGetInstanceProcAddr(ptr::null_mut(), proc_name.as_ptr(), &mut proc),
                XR_ERROR_HANDLE_INVALID
            );
        }
    }

    #[test]
    fn loader_runtime_negotiation_validates_structs_and_returns_dispatch() {
        let loader = XrNegotiateLoaderInfo {
            struct_type: XR_LOADER_INTERFACE_STRUCT_LOADER_INFO,
            struct_version: XR_LOADER_INFO_STRUCT_VERSION,
            struct_size: size_of::<XrNegotiateLoaderInfo>(),
            min_interface_version: 1,
            max_interface_version: 1,
            min_api_version: XR_API_VERSION_1_0_0,
            max_api_version: XR_API_VERSION_1_0_0,
        };
        let mut request = XrNegotiateRuntimeRequest {
            struct_type: XR_LOADER_INTERFACE_STRUCT_RUNTIME_REQUEST,
            struct_version: XR_RUNTIME_INFO_STRUCT_VERSION,
            struct_size: size_of::<XrNegotiateRuntimeRequest>(),
            runtime_interface_version: 0,
            runtime_api_version: 0,
            get_instance_proc_addr: xrGetInstanceProcAddr,
        };
        unsafe {
            assert_eq!(
                xrNegotiateLoaderRuntimeInterface(&loader, &mut request),
                XR_SUCCESS
            );
            assert_eq!(request.runtime_interface_version, 1);
            assert_eq!(request.runtime_api_version, XR_API_VERSION_1_0_0);

            let mut bad_loader = loader;
            bad_loader.struct_size -= 1;
            assert_eq!(
                xrNegotiateLoaderRuntimeInterface(&bad_loader, &mut request),
                XR_ERROR_INITIALIZATION_FAILED
            );

            let mut incompatible = loader;
            incompatible.min_interface_version = 2;
            assert_eq!(
                xrNegotiateLoaderRuntimeInterface(&incompatible, &mut request),
                XR_ERROR_INITIALIZATION_FAILED
            );
        }
    }

    #[test]
    fn openxr_instance_creation_rejects_unsupported_extensions_and_bad_struct_types() {
        let mut create = create_info();
        let mut instance = ptr::null_mut();
        unsafe {
            create.type_ = XR_TYPE_SYSTEM_GET_INFO;
            assert_eq!(
                xrCreateInstance(&create, &mut instance),
                XR_ERROR_VALIDATION_FAILURE
            );

            create = create_info();
            let unknown_extension = std::ffi::CString::new("XR_UNKNOWN_graphics_extension").unwrap();
            let extension_names = [unknown_extension.as_ptr()];
            create.enabled_extension_count = 1;
            create.enabled_extension_names = extension_names.as_ptr();
            assert_eq!(
                xrCreateInstance(&create, &mut instance),
                XR_ERROR_EXTENSION_NOT_PRESENT
            );
        }
    }
}
