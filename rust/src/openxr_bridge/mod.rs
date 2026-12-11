//! OpenXR-shaped bridge → phone graphics + input.

pub mod frame_loop;
pub mod swapchain;
pub mod view;
pub mod composition;

pub use composition::{CompositionLayer, LayerType};
pub use frame_loop::{FrameLoop, FrameLoopState, FrameSubmit};
pub use swapchain::{Swapchain, SwapchainCreateInfo, SwapchainFormat, SwapchainImage};
pub use view::{ViewConfig, ViewPose, Fov};
