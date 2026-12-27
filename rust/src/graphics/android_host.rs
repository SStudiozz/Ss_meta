//! Real Android window graphics presenters used by the SS_META host preview.
//!
//! This is a device-facing bootstrap, not yet an OpenXR compositor. It owns
//! the ANativeWindow acquired from Java and presents a diagnostic clear frame
//! through either EGL/GLES 3 or Vulkan + VK_KHR_swapchain.

use once_cell::sync::Lazy;
use std::ffi::{c_void, CString};
use std::sync::Mutex;

#[link(name = "android")]
extern "C" {
    fn ANativeWindow_release(window: *mut c_void);
    fn ANativeWindow_getWidth(window: *mut c_void) -> i32;
    fn ANativeWindow_getHeight(window: *mut c_void) -> i32;
}

static HOST: Lazy<Mutex<Option<Host>>> = Lazy::new(|| Mutex::new(None));

enum Host {
    Gles(EglHost),
    Vulkan(VulkanHost),
}

unsafe impl Send for Host {}

impl Host {
    fn draw(&mut self) -> Result<(), String> {
        match self {
            Host::Gles(host) => host.draw(),
            Host::Vulkan(host) => host.draw(),
        }
    }
}

pub fn attach(window: *mut c_void, prefer_vulkan: bool) -> Result<String, String> {
    if window.is_null() {
        return Err("Android Surface produced a null ANativeWindow".into());
    }
    detach();

    let result = if prefer_vulkan {
        VulkanHost::new(window)
            .map(Host::Vulkan)
            .map(|host| (host, "Vulkan / Android surface / swapchain"))
            .or_else(|vk_error| {
                EglHost::new(window)
                    .map(Host::Gles)
                    .map(|host| (host, "OpenGL ES 3 / EGL (Vulkan fallback)"))
                    .map_err(|gles_error| format!("Vulkan failed: {vk_error}; GLES failed: {gles_error}"))
            })
    } else {
        EglHost::new(window)
            .map(Host::Gles)
            .map(|host| (host, "OpenGL ES 3 / EGL"))
            .or_else(|gles_error| {
                VulkanHost::new(window)
                    .map(Host::Vulkan)
                    .map(|host| (host, "Vulkan / Android surface / swapchain (GLES fallback)"))
                    .map_err(|vk_error| format!("GLES failed: {gles_error}; Vulkan failed: {vk_error}"))
            })
    };

    match result {
        Ok((host, label)) => {
            *HOST.lock().unwrap_or_else(|e| e.into_inner()) = Some(host);
            Ok(format!("ready: {label}"))
        }
        Err(error) => {
            unsafe { ANativeWindow_release(window) };
            Err(error)
        }
    }
}

pub fn draw() -> Result<(), String> {
    HOST.lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_mut()
        .ok_or_else(|| "no graphics surface attached".to_string())?
        .draw()
}

pub fn detach() {
    let old = HOST.lock().unwrap_or_else(|e| e.into_inner()).take();
    drop(old);
}

#[cfg(target_os = "android")]
struct EglHost {
    window: *mut c_void,
    display: *mut c_void,
    surface: *mut c_void,
    context: *mut c_void,
    width: i32,
    height: i32,
}

#[cfg(target_os = "android")]
unsafe impl Send for EglHost {}

#[cfg(target_os = "android")]
type EGLint = i32;
#[cfg(target_os = "android")]
type EGLBoolean = u32;

#[cfg(target_os = "android")]
const EGL_NONE: EGLint = 0x3038;
#[cfg(target_os = "android")]
const EGL_RED_SIZE: EGLint = 0x3024;
#[cfg(target_os = "android")]
const EGL_GREEN_SIZE: EGLint = 0x3023;
#[cfg(target_os = "android")]
const EGL_BLUE_SIZE: EGLint = 0x3022;
#[cfg(target_os = "android")]
const EGL_ALPHA_SIZE: EGLint = 0x3021;
#[cfg(target_os = "android")]
const EGL_DEPTH_SIZE: EGLint = 0x3025;
#[cfg(target_os = "android")]
const EGL_RENDERABLE_TYPE: EGLint = 0x3040;
#[cfg(target_os = "android")]
const EGL_OPENGL_ES3_BIT: EGLint = 0x0040;
#[cfg(target_os = "android")]
const EGL_CONTEXT_CLIENT_VERSION: EGLint = 0x3098;
#[cfg(target_os = "android")]
const EGL_OPENGL_ES_API: u32 = 0x30A0;
#[cfg(target_os = "android")]
const EGL_WIDTH: EGLint = 0x3057;
#[cfg(target_os = "android")]
const EGL_HEIGHT: EGLint = 0x3056;
#[cfg(target_os = "android")]
const GL_COLOR_BUFFER_BIT: u32 = 0x00004000;

#[cfg(target_os = "android")]
#[link(name = "EGL")]
extern "C" {
    fn eglGetDisplay(native_display: *mut c_void) -> *mut c_void;
    fn eglInitialize(display: *mut c_void, major: *mut EGLint, minor: *mut EGLint) -> EGLBoolean;
    fn eglChooseConfig(display: *mut c_void, attributes: *const EGLint, configs: *mut *mut c_void, config_size: EGLint, count: *mut EGLint) -> EGLBoolean;
    fn eglBindAPI(api: u32) -> EGLBoolean;
    fn eglCreateWindowSurface(display: *mut c_void, config: *mut c_void, window: *mut c_void, attributes: *const EGLint) -> *mut c_void;
    fn eglCreateContext(display: *mut c_void, config: *mut c_void, share: *mut c_void, attributes: *const EGLint) -> *mut c_void;
    fn eglMakeCurrent(display: *mut c_void, draw: *mut c_void, read: *mut c_void, context: *mut c_void) -> EGLBoolean;
    fn eglQuerySurface(display: *mut c_void, surface: *mut c_void, attribute: EGLint, value: *mut EGLint) -> EGLBoolean;
    fn eglSwapBuffers(display: *mut c_void, surface: *mut c_void) -> EGLBoolean;
    fn eglSwapInterval(display: *mut c_void, interval: EGLint) -> EGLBoolean;
    fn eglGetError() -> EGLint;
    fn eglDestroySurface(display: *mut c_void, surface: *mut c_void) -> EGLBoolean;
    fn eglDestroyContext(display: *mut c_void, context: *mut c_void) -> EGLBoolean;
    fn eglTerminate(display: *mut c_void) -> EGLBoolean;
    fn eglReleaseThread() -> EGLBoolean;
}

#[cfg(target_os = "android")]
#[link(name = "GLESv3")]
extern "C" {
    fn glViewport(x: i32, y: i32, width: i32, height: i32);
    fn glClearColor(red: f32, green: f32, blue: f32, alpha: f32);
    fn glClear(mask: u32);
}

#[cfg(target_os = "android")]
impl EglHost {
    fn new(window: *mut c_void) -> Result<Self, String> {
        unsafe {
            let display = eglGetDisplay(std::ptr::null_mut());
            if display.is_null() {
                return Err(format!("eglGetDisplay failed: 0x{:04x}", eglGetError()));
            }
            let mut major = 0;
            let mut minor = 0;
            if eglInitialize(display, &mut major, &mut minor) == 0 {
                return Err(format!("eglInitialize failed: 0x{:04x}", eglGetError()));
            }
            let attributes = [
                EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8, EGL_ALPHA_SIZE, 8,
                EGL_DEPTH_SIZE, 16, EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT, EGL_NONE,
            ];
            let mut config = std::ptr::null_mut();
            let mut count = 0;
            if eglChooseConfig(display, attributes.as_ptr(), &mut config, 1, &mut count) == 0 || count == 0 {
                let error = eglGetError();
                eglTerminate(display);
                return Err(format!("no EGL config for GLES 3: 0x{error:04x}"));
            }
            if eglBindAPI(EGL_OPENGL_ES_API) == 0 {
                let error = eglGetError();
                eglTerminate(display);
                return Err(format!("eglBindAPI failed: 0x{error:04x}"));
            }
            let surface = eglCreateWindowSurface(display, config, window, [EGL_NONE].as_ptr());
            if surface.is_null() {
                let error = eglGetError();
                eglTerminate(display);
                return Err(format!("eglCreateWindowSurface failed: 0x{error:04x}"));
            }
            let context_attributes = [EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE];
            let context = eglCreateContext(display, config, std::ptr::null_mut(), context_attributes.as_ptr());
            if context.is_null() {
                let error = eglGetError();
                eglDestroySurface(display, surface);
                eglTerminate(display);
                return Err(format!("eglCreateContext(GLES 3) failed: 0x{error:04x}"));
            }
            if eglMakeCurrent(display, surface, surface, context) == 0 {
                let error = eglGetError();
                eglDestroyContext(display, context);
                eglDestroySurface(display, surface);
                eglTerminate(display);
                return Err(format!("eglMakeCurrent failed: 0x{error:04x}"));
            }
            let mut width = 0;
            let mut height = 0;
            eglQuerySurface(display, surface, EGL_WIDTH, &mut width);
            eglQuerySurface(display, surface, EGL_HEIGHT, &mut height);
            eglSwapInterval(display, 1);
            Ok(Self { window, display, surface, context, width, height })
        }
    }

    fn draw(&mut self) -> Result<(), String> {
        unsafe {
            if eglMakeCurrent(self.display, self.surface, self.surface, self.context) == 0 {
                return Err(format!("eglMakeCurrent lost: 0x{:04x}", eglGetError()));
            }
            let mut width = 0;
            let mut height = 0;
            eglQuerySurface(self.display, self.surface, EGL_WIDTH, &mut width);
            eglQuerySurface(self.display, self.surface, EGL_HEIGHT, &mut height);
            self.width = width;
            self.height = height;
            glViewport(0, 0, width.max(1), height.max(1));
            glClearColor(0.025, 0.045, 0.075, 1.0);
            glClear(GL_COLOR_BUFFER_BIT);
            if eglSwapBuffers(self.display, self.surface) == 0 {
                return Err(format!("eglSwapBuffers failed: 0x{:04x}", eglGetError()));
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "android")]
impl Drop for EglHost {
    fn drop(&mut self) {
        unsafe {
            eglMakeCurrent(self.display, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            eglDestroyContext(self.display, self.context);
            eglDestroySurface(self.display, self.surface);
            eglTerminate(self.display);
            eglReleaseThread();
            ANativeWindow_release(self.window);
        }
    }
}

#[cfg(target_os = "android")]
struct VulkanHost {
    window: *mut c_void,
    instance: ash::Instance,
    surface_loader: ash::extensions::khr::Surface,
    surface: ash::vk::SurfaceKHR,
    device: ash::Device,
    queue: ash::vk::Queue,
    swapchain_loader: ash::extensions::khr::Swapchain,
    swapchain: ash::vk::SwapchainKHR,
    render_pass: ash::vk::RenderPass,
    image_views: Vec<ash::vk::ImageView>,
    framebuffers: Vec<ash::vk::Framebuffer>,
    command_pool: ash::vk::CommandPool,
    command_buffers: Vec<ash::vk::CommandBuffer>,
    image_available: ash::vk::Semaphore,
    render_finished: ash::vk::Semaphore,
    in_flight: ash::vk::Fence,
}

#[cfg(target_os = "android")]
unsafe impl Send for VulkanHost {}

#[cfg(target_os = "android")]
impl VulkanHost {
    fn new(window: *mut c_void) -> Result<Self, String> {
        use ash::{vk, Entry};
        use ash::extensions::khr::{AndroidSurface, Surface, Swapchain};

        let entry = unsafe { Entry::load().map_err(|e| format!("Vulkan loader unavailable: {e}"))? };
        let app = CString::new("SS_META").unwrap();
        let app_info = vk::ApplicationInfo::builder()
            .application_name(&app)
            .application_version(1)
            .engine_name(&app)
            .engine_version(1)
            .api_version(vk::API_VERSION_1_0);
        let extensions = [Surface::name().as_ptr(), AndroidSurface::name().as_ptr()];
        let create_info = vk::InstanceCreateInfo::builder()
            .application_info(&app_info)
            .enabled_extension_names(&extensions);
        let instance = unsafe { entry.create_instance(&create_info, None).map_err(|e| format!("vkCreateInstance: {e:?}"))? };
        let surface_loader = Surface::new(&entry, &instance);
        let android_surface = AndroidSurface::new(&entry, &instance);
        let surface_info = vk::AndroidSurfaceCreateInfoKHR::builder()
            .window(window.cast::<vk::ANativeWindow>());
        let surface = unsafe { android_surface.create_android_surface(&surface_info, None).map_err(|e| {
            instance.destroy_instance(None);
            format!("vkCreateAndroidSurfaceKHR: {e:?}")
        })? };

        let setup = (|| -> Result<(ash::Device, vk::Queue, Swapchain, vk::SwapchainKHR, vk::RenderPass, Vec<vk::ImageView>, Vec<vk::Framebuffer>, vk::CommandPool, Vec<vk::CommandBuffer>, vk::Semaphore, vk::Semaphore, vk::Fence), String> {
            let physical_devices = unsafe { instance.enumerate_physical_devices().map_err(|e| format!("vkEnumeratePhysicalDevices: {e:?}"))? };
            let mut selected = None;
            for physical in physical_devices {
                let families = unsafe { instance.get_physical_device_queue_family_properties(physical) };
                for (index, family) in families.iter().enumerate() {
                    if family.queue_flags.contains(vk::QueueFlags::GRAPHICS)
                        && unsafe { surface_loader.get_physical_device_surface_support(physical, index as u32, surface).map_err(|e| format!("vkGetPhysicalDeviceSurfaceSupportKHR: {e:?}"))? }
                    {
                        selected = Some((physical, index as u32));
                        break;
                    }
                }
                if selected.is_some() { break; }
            }
            let (physical, queue_family) = selected.ok_or_else(|| "no Vulkan queue supports graphics + Android surface presentation".to_string())?;
            let priority = [1.0f32];
            let queue_info = [vk::DeviceQueueCreateInfo::builder().queue_family_index(queue_family).queue_priorities(&priority).build()];
            let device_extensions = [Swapchain::name().as_ptr()];
            let device_info = vk::DeviceCreateInfo::builder().queue_create_infos(&queue_info).enabled_extension_names(&device_extensions);
            let device = unsafe { instance.create_device(physical, &device_info, None).map_err(|e| format!("vkCreateDevice: {e:?}"))? };
            let queue = unsafe { device.get_device_queue(queue_family, 0) };
            let swapchain_loader = Swapchain::new(&instance, &device);
            let capabilities = unsafe { surface_loader.get_physical_device_surface_capabilities(physical, surface).map_err(|e| format!("surface capabilities: {e:?}"))? };
            let formats = unsafe { surface_loader.get_physical_device_surface_formats(physical, surface).map_err(|e| format!("surface formats: {e:?}"))? };
            if formats.is_empty() { return Err("Vulkan surface exposes no formats".into()); }
            let chosen_format = formats.iter().copied().find(|f| f.format == vk::Format::B8G8R8A8_UNORM).unwrap_or(formats[0]);
            let width = unsafe { ANativeWindow_getWidth(window).max(1) as u32 };
            let height = unsafe { ANativeWindow_getHeight(window).max(1) as u32 };
            let extent = if capabilities.current_extent.width != u32::MAX {
                capabilities.current_extent
            } else {
                vk::Extent2D {
                    width: width.clamp(capabilities.min_image_extent.width, capabilities.max_image_extent.width),
                    height: height.clamp(capabilities.min_image_extent.height, capabilities.max_image_extent.height),
                }
            };
            let desired_count = capabilities.min_image_count.saturating_add(1);
            let image_count = if capabilities.max_image_count == 0 { desired_count } else { desired_count.min(capabilities.max_image_count) };
            let composite_alpha = [
                vk::CompositeAlphaFlagsKHR::OPAQUE,
                vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED,
                vk::CompositeAlphaFlagsKHR::POST_MULTIPLIED,
                vk::CompositeAlphaFlagsKHR::INHERIT,
            ].iter().copied().find(|flag| capabilities.supported_composite_alpha.contains(*flag)).unwrap_or(vk::CompositeAlphaFlagsKHR::OPAQUE);
            let swapchain_info = vk::SwapchainCreateInfoKHR::builder()
                .surface(surface)
                .min_image_count(image_count)
                .image_format(chosen_format.format)
                .image_color_space(chosen_format.color_space)
                .image_extent(extent)
                .image_array_layers(1)
                .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
                .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
                .pre_transform(capabilities.current_transform)
                .composite_alpha(composite_alpha)
                .present_mode(vk::PresentModeKHR::FIFO)
                .clipped(true);
            let swapchain = unsafe { swapchain_loader.create_swapchain(&swapchain_info, None).map_err(|e| format!("vkCreateSwapchainKHR: {e:?}"))? };
            let images = unsafe { swapchain_loader.get_swapchain_images(swapchain).map_err(|e| format!("vkGetSwapchainImagesKHR: {e:?}"))? };
            let mut image_views = Vec::with_capacity(images.len());
            for image in &images {
                let view_info = vk::ImageViewCreateInfo::builder()
                    .image(*image)
                    .view_type(vk::ImageViewType::TYPE_2D)
                    .format(chosen_format.format)
                    .components(vk::ComponentMapping::default())
                    .subresource_range(vk::ImageSubresourceRange {
                        aspect_mask: vk::ImageAspectFlags::COLOR,
                        base_mip_level: 0,
                        level_count: 1,
                        base_array_layer: 0,
                        layer_count: 1,
                    });
                image_views.push(unsafe { device.create_image_view(&view_info, None).map_err(|e| format!("vkCreateImageView: {e:?}"))? });
            }
            let attachment = vk::AttachmentDescription::builder()
                .format(chosen_format.format)
                .samples(vk::SampleCountFlags::TYPE_1)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .store_op(vk::AttachmentStoreOp::STORE)
                .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
                .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
                .initial_layout(vk::ImageLayout::UNDEFINED)
                .final_layout(vk::ImageLayout::PRESENT_SRC_KHR)
                .build();
            let color_ref = vk::AttachmentReference { attachment: 0, layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL };
            let subpass = vk::SubpassDescription::builder()
                .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
                .color_attachments(std::slice::from_ref(&color_ref))
                .build();
            let dependency = vk::SubpassDependency::builder()
                .src_subpass(vk::SUBPASS_EXTERNAL)
                .dst_subpass(0)
                .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
                .dst_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
                .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
                .build();
            let render_info = vk::RenderPassCreateInfo::builder()
                .attachments(std::slice::from_ref(&attachment))
                .subpasses(std::slice::from_ref(&subpass))
                .dependencies(std::slice::from_ref(&dependency));
            let render_pass = unsafe { device.create_render_pass(&render_info, None).map_err(|e| format!("vkCreateRenderPass: {e:?}"))? };
            let mut framebuffers = Vec::with_capacity(image_views.len());
            for view in &image_views {
                let attachments = [*view];
                let framebuffer_info = vk::FramebufferCreateInfo::builder()
                    .render_pass(render_pass)
                    .attachments(&attachments)
                    .width(extent.width)
                    .height(extent.height)
                    .layers(1);
                framebuffers.push(unsafe { device.create_framebuffer(&framebuffer_info, None).map_err(|e| format!("vkCreateFramebuffer: {e:?}"))? });
            }
            let command_pool_info = vk::CommandPoolCreateInfo::builder()
                .queue_family_index(queue_family)
                .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER);
            let command_pool = unsafe { device.create_command_pool(&command_pool_info, None).map_err(|e| format!("vkCreateCommandPool: {e:?}"))? };
            let allocate_info = vk::CommandBufferAllocateInfo::builder()
                .command_pool(command_pool)
                .level(vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(framebuffers.len() as u32);
            let command_buffers = unsafe { device.allocate_command_buffers(&allocate_info).map_err(|e| format!("vkAllocateCommandBuffers: {e:?}"))? };
            for (index, command) in command_buffers.iter().enumerate() {
                let begin = vk::CommandBufferBeginInfo::builder();
                unsafe {
                    device.begin_command_buffer(*command, &begin).map_err(|e| format!("vkBeginCommandBuffer: {e:?}"))?;
                    let clear = [vk::ClearValue { color: vk::ClearColorValue { float32: [0.025, 0.045, 0.075, 1.0] } }];
                    let render_begin = vk::RenderPassBeginInfo::builder()
                        .render_pass(render_pass)
                        .framebuffer(framebuffers[index])
                        .render_area(vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent })
                        .clear_values(&clear);
                    device.cmd_begin_render_pass(*command, &render_begin, vk::SubpassContents::INLINE);
                    device.cmd_end_render_pass(*command);
                    device.end_command_buffer(*command).map_err(|e| format!("vkEndCommandBuffer: {e:?}"))?;
                }
            }
            let semaphore_info = vk::SemaphoreCreateInfo::default();
            let image_available = unsafe { device.create_semaphore(&semaphore_info, None).map_err(|e| format!("vkCreateSemaphore: {e:?}"))? };
            let render_finished = unsafe { device.create_semaphore(&semaphore_info, None).map_err(|e| format!("vkCreateSemaphore: {e:?}"))? };
            let fence_info = vk::FenceCreateInfo::builder().flags(vk::FenceCreateFlags::SIGNALED);
            let in_flight = unsafe { device.create_fence(&fence_info, None).map_err(|e| format!("vkCreateFence: {e:?}"))? };
            Ok((device, queue, swapchain_loader, swapchain, render_pass, image_views, framebuffers, command_pool, command_buffers, image_available, render_finished, in_flight))
        })();

        match setup {
            Ok((device, queue, swapchain_loader, swapchain, render_pass, image_views, framebuffers, command_pool, command_buffers, image_available, render_finished, in_flight)) => {
                Ok(Self { window, instance, surface_loader, surface, device, queue, swapchain_loader, swapchain, render_pass, image_views, framebuffers, command_pool, command_buffers, image_available, render_finished, in_flight })
            }
            Err(error) => {
                unsafe {
                    surface_loader.destroy_surface(surface, None);
                    instance.destroy_instance(None);
                }
                Err(error)
            }
        }
    }

    fn draw(&mut self) -> Result<(), String> {
        use ash::vk;
        unsafe {
            self.device.wait_for_fences(&[self.in_flight], true, u64::MAX).map_err(|e| format!("vkWaitForFences: {e:?}"))?;
            let (image_index, _) = self.swapchain_loader.acquire_next_image(
                self.swapchain, u64::MAX, self.image_available, vk::Fence::null()
            ).map_err(|e| format!("vkAcquireNextImageKHR: {e:?}"))?;
            self.device.reset_fences(&[self.in_flight]).map_err(|e| format!("vkResetFences: {e:?}"))?;
            let wait_stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
            let wait_semaphores = [self.image_available];
            let signal_semaphores = [self.render_finished];
            let commands = [self.command_buffers[image_index as usize]];
            let submit = vk::SubmitInfo::builder()
                .wait_semaphores(&wait_semaphores)
                .wait_dst_stage_mask(&wait_stages)
                .command_buffers(&commands)
                .signal_semaphores(&signal_semaphores);
            self.device.queue_submit(self.queue, &[submit.build()], self.in_flight)
                .map_err(|e| format!("vkQueueSubmit: {e:?}"))?;
            let swapchains = [self.swapchain];
            let indices = [image_index];
            let present = vk::PresentInfoKHR::builder()
                .wait_semaphores(&signal_semaphores)
                .swapchains(&swapchains)
                .image_indices(&indices);
            self.swapchain_loader.queue_present(self.queue, &present)
                .map_err(|e| format!("vkQueuePresentKHR: {e:?}"))?;
        }
        Ok(())
    }
}

#[cfg(target_os = "android")]
impl Drop for VulkanHost {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            self.device.destroy_fence(self.in_flight, None);
            self.device.destroy_semaphore(self.render_finished, None);
            self.device.destroy_semaphore(self.image_available, None);
            self.device.free_command_buffers(self.command_pool, &self.command_buffers);
            self.device.destroy_command_pool(self.command_pool, None);
            for framebuffer in &self.framebuffers { self.device.destroy_framebuffer(*framebuffer, None); }
            self.device.destroy_render_pass(self.render_pass, None);
            for view in &self.image_views { self.device.destroy_image_view(*view, None); }
            self.swapchain_loader.destroy_swapchain(self.swapchain, None);
            self.device.destroy_device(None);
            self.surface_loader.destroy_surface(self.surface, None);
            self.instance.destroy_instance(None);
            ANativeWindow_release(self.window);
        }
    }
}

#[cfg(not(target_os = "android"))]
struct EglHost;

#[cfg(not(target_os = "android"))]
impl EglHost {
    fn new(_window: *mut c_void) -> Result<Self, String> { Err("EGL window rendering requires Android".into()) }
    fn draw(&mut self) -> Result<(), String> { Err("EGL window rendering requires Android".into()) }
}

#[cfg(not(target_os = "android"))]
struct VulkanHost;

#[cfg(not(target_os = "android"))]
impl VulkanHost {
    fn new(_window: *mut c_void) -> Result<Self, String> { Err("Vulkan Android surface rendering requires Android".into()) }
    fn draw(&mut self) -> Result<(), String> { Err("Vulkan Android surface rendering requires Android".into()) }
}
