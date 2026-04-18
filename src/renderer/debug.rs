use crate::debug_tools::{DebugDrawList, DebugViewState};

#[derive(Default)]
pub struct DebugRenderer {
    pub state: DebugViewState,
    pub draws: DebugDrawList,
}

impl DebugRenderer {
    pub fn begin_frame(&mut self) {
        self.draws.clear();
    }

    pub fn state(&self) -> &DebugViewState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut DebugViewState {
        &mut self.state
    }
}
