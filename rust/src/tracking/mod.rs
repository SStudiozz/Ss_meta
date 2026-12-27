//! Mobile tracking inputs and virtual head-pose helpers.

pub mod head_pose;

use self::head_pose::HeadPose;
use once_cell::sync::Lazy;
use std::sync::Mutex;

static TOUCH_HEAD_POSE: Lazy<Mutex<HeadPose>> = Lazy::new(|| Mutex::new(HeadPose::default()));

pub fn with_touch_head_pose<R>(f: impl FnOnce(&mut HeadPose) -> R) -> R {
    f(&mut TOUCH_HEAD_POSE.lock().unwrap())
}
