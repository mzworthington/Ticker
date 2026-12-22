#![no_std]

mod mailbox;
mod poll;

pub use mailbox::{render_panel, DisplayMailbox, SkyPanelState};
pub use matrix_display::{FrameBuffer, Rgb8, FRAME_HEIGHT, FRAME_WIDTH};
pub use poll::{format_bearer_header, poll_edge, EdgeHttpClient, HttpResponse, EDGE_POLL_PATH};
pub use sky_display::{
    decode_sky_response, logo_resolves, render_diagnostic_frame, render_sky_frame,
    should_refresh_sighting, SkyPollError, CYCLE_DWELL_SECS, EDGE_URL, POLL_INTERVAL_SECS,
};

pub const USER_AGENT: &str = "sky-ticker-pico/0.1";
pub const WORKSPACE_MEMBER: &str = "sky-pico";
pub const DIAGNOSTIC_FLASH_MS: u32 = 2_000;
/// Core1 paints a 6 KiB framebuffer while cloning a ~1 KiB `SkyPanelState`.
/// 16 KiB overflowed on the first sighting and left the HUB75 panel dark.
pub const CORE1_STACK_BYTES: usize = 32_768;
