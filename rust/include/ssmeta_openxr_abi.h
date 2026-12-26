#ifndef SS_META_OPENXR_ABI_H
#define SS_META_OPENXR_ABI_H

/*
 * SS_META app-local OpenXR ABI subset.
 *
 * This header describes only the core functions currently exported by
 * ssmeta_native. It is not a runtime-discovery/loader negotiation header.
 * Keep these declarations synchronized with rust/src/openxr_abi.rs and the
 * Khronos OpenXR core header.
 */
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef int32_t XrResult;
typedef int32_t XrStructureType;
typedef int32_t XrFormFactor;
typedef uint32_t XrBool32;
typedef uint64_t XrFlags64;
typedef uint64_t XrVersion;
typedef uint64_t XrSystemId;
typedef struct XrInstance_T* XrInstance;

typedef void (*PFN_xrVoidFunction)(void);

#define XR_SUCCESS 0
#define XR_ERROR_VALIDATION_FAILURE (-1)
#define XR_ERROR_API_VERSION_UNSUPPORTED (-4)
#define XR_ERROR_FUNCTION_UNSUPPORTED (-7)
#define XR_ERROR_EXTENSION_NOT_PRESENT (-9)
#define XR_ERROR_HANDLE_INVALID (-12)
#define XR_ERROR_SYSTEM_INVALID (-18)
#define XR_ERROR_FORM_FACTOR_UNSUPPORTED (-34)
#define XR_ERROR_API_LAYER_NOT_PRESENT (-36)

#define XR_TYPE_INSTANCE_CREATE_INFO 3
#define XR_TYPE_SYSTEM_GET_INFO 4
#define XR_TYPE_SYSTEM_PROPERTIES 5
#define XR_TYPE_GRAPHICS_REQUIREMENTS_OPENGL_ES_KHR 1000024002
#define XR_TYPE_GRAPHICS_REQUIREMENTS_VULKAN_KHR 1000090002

#define XR_KHR_OPENGL_ES_ENABLE_EXTENSION_NAME "XR_KHR_opengl_es_enable"
#define XR_KHR_OPENGL_ES_ENABLE_SPEC_VERSION 8
#define XR_KHR_VULKAN_ENABLE_EXTENSION_NAME "XR_KHR_vulkan_enable"
#define XR_KHR_VULKAN_ENABLE_SPEC_VERSION 8

#define XR_FORM_FACTOR_HEAD_MOUNTED_DISPLAY 1
#define XR_FORM_FACTOR_HANDHELD_DISPLAY 2

#define XR_MAX_APPLICATION_NAME_SIZE 128
#define XR_MAX_ENGINE_NAME_SIZE 128
#define XR_MAX_SYSTEM_NAME_SIZE 256

#define XR_NULL_SYSTEM_ID UINT64_C(0)
#define XR_MAKE_VERSION(major, minor, patch) \
    ((((uint64_t)(major)) << 48) | (((uint64_t)(minor)) << 32) | (uint64_t)(patch))
#define XR_API_VERSION_1_0 XR_MAKE_VERSION(1, 0, 0)

typedef struct XrApplicationInfo {
    char applicationName[XR_MAX_APPLICATION_NAME_SIZE];
    uint32_t applicationVersion;
    char engineName[XR_MAX_ENGINE_NAME_SIZE];
    uint32_t engineVersion;
    XrVersion apiVersion;
} XrApplicationInfo;

typedef struct XrInstanceCreateInfo {
    XrStructureType type;
    const void* next;
    XrFlags64 createFlags;
    XrApplicationInfo applicationInfo;
    uint32_t enabledApiLayerCount;
    const char* const* enabledApiLayerNames;
    uint32_t enabledExtensionCount;
    const char* const* enabledExtensionNames;
} XrInstanceCreateInfo;

typedef struct XrGraphicsRequirementsOpenGLESKHR {
    XrStructureType type;
    void* next;
    XrVersion minApiVersionSupported;
    XrVersion maxApiVersionSupported;
} XrGraphicsRequirementsOpenGLESKHR;

typedef struct XrGraphicsRequirementsVulkanKHR {
    XrStructureType type;
    void* next;
    uint64_t minApiVersionSupported;
    uint64_t maxApiVersionSupported;
} XrGraphicsRequirementsVulkanKHR;

typedef struct XrSystemGetInfo {
    XrStructureType type;
    const void* next;
    XrFormFactor formFactor;
} XrSystemGetInfo;

typedef struct XrSystemGraphicsProperties {
    uint32_t maxSwapchainImageHeight;
    uint32_t maxSwapchainImageWidth;
    uint32_t maxLayerCount;
} XrSystemGraphicsProperties;

typedef struct XrSystemTrackingProperties {
    XrBool32 orientationTracking;
    XrBool32 positionTracking;
} XrSystemTrackingProperties;

typedef struct XrSystemProperties {
    XrStructureType type;
    void* next;
    XrSystemId systemId;
    uint32_t vendorId;
    char systemName[XR_MAX_SYSTEM_NAME_SIZE];
    XrSystemGraphicsProperties graphicsProperties;
    XrSystemTrackingProperties trackingProperties;
} XrSystemProperties;

XrResult xrGetInstanceProcAddr(
    XrInstance instance,
    const char* name,
    PFN_xrVoidFunction* function
);

XrResult xrCreateInstance(
    const XrInstanceCreateInfo* createInfo,
    XrInstance* instance
);

XrResult xrDestroyInstance(XrInstance instance);

XrResult xrGetSystem(
    XrInstance instance,
    const XrSystemGetInfo* getInfo,
    XrSystemId* systemId
);

XrResult xrGetSystemProperties(
    XrInstance instance,
    XrSystemId systemId,
    XrSystemProperties* properties
);

XrResult xrGetOpenGLESGraphicsRequirementsKHR(
    XrInstance instance,
    XrSystemId systemId,
    XrGraphicsRequirementsOpenGLESKHR* requirements
);

XrResult xrGetVulkanGraphicsRequirementsKHR(
    XrInstance instance,
    XrSystemId systemId,
    XrGraphicsRequirementsVulkanKHR* requirements
);

XrResult xrGetVulkanInstanceExtensionsKHR(
    XrInstance instance,
    XrSystemId systemId,
    uint32_t bufferCapacityInput,
    uint32_t* bufferCountOutput,
    char* buffer
);

XrResult xrGetVulkanDeviceExtensionsKHR(
    XrInstance instance,
    XrSystemId systemId,
    uint32_t bufferCapacityInput,
    uint32_t* bufferCountOutput,
    char* buffer
);

XrResult xrGetVulkanGraphicsDeviceKHR(
    XrInstance instance,
    XrSystemId systemId,
    void* vkInstance,
    void** vkPhysicalDevice
);

#ifdef __cplusplus
}
#endif

#endif /* SS_META_OPENXR_ABI_H */
