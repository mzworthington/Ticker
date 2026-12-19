use matrix_display::FrameBuffer;
use sky_display::{render_diagnostic_frame, render_sky_frame};
use sky_protocol::SkyPayload;

#[derive(Debug, Clone, PartialEq)]
pub struct SkyPanelState {
    payload: SkyPayload,
    elapsed_secs: u32,
    diagnostic: Option<bool>,
}

impl SkyPanelState {
    #[must_use]
    pub const fn empty_sky() -> Self {
        Self {
            payload: SkyPayload::empty_sky(),
            elapsed_secs: 0,
            diagnostic: None,
        }
    }

    #[must_use]
    pub const fn sighting(payload: SkyPayload, elapsed_secs: u32) -> Self {
        Self {
            payload,
            elapsed_secs,
            diagnostic: None,
        }
    }

    #[must_use]
    pub const fn diagnostic(last_poll_ok: bool) -> Self {
        Self {
            payload: SkyPayload::empty_sky(),
            elapsed_secs: 0,
            diagnostic: Some(last_poll_ok),
        }
    }
}

#[must_use]
pub fn render_panel(state: &SkyPanelState) -> FrameBuffer {
    state.diagnostic.map_or_else(
        || render_sky_frame(&state.payload, state.elapsed_secs),
        render_diagnostic_frame,
    )
}

#[derive(Debug, Clone, PartialEq)]
pub struct DisplayMailbox {
    latest: SkyPanelState,
}

impl DisplayMailbox {
    #[must_use]
    pub const fn new(initial: SkyPanelState) -> Self {
        Self { latest: initial }
    }

    pub fn publish(&mut self, state: SkyPanelState) {
        self.latest = state;
    }

    #[must_use]
    pub fn latest(&self) -> SkyPanelState {
        self.latest.clone()
    }
}
