//! Frame lifecycle tracking. No real compositor wait/submit yet.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FramePhase {
    #[default]
    Idle,
    Wait,
    Begin,
    End,
}

#[derive(Debug, Clone, Default)]
pub struct FrameState {
    pub phase: FramePhase,
    pub frame_index: u64,
    pub predicted_display_time_ns: i64,
}

impl FrameState {
    pub fn wait_frame(&mut self) {
        self.phase = FramePhase::Wait;
        self.frame_index = self.frame_index.wrapping_add(1);
    }

    pub fn begin_frame(&mut self) {
        self.phase = FramePhase::Begin;
    }

    pub fn end_frame(&mut self) {
        self.phase = FramePhase::End;
    }

    pub fn reset(&mut self) {
        self.phase = FramePhase::Idle;
    }
}
