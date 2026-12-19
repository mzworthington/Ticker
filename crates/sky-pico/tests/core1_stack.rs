use core::mem::size_of;

use matrix_display::FrameBuffer;
use sky_pico::{SkyPanelState, CORE1_STACK_BYTES};

const LOGO_SPRITE_BYTES: usize = 16 * 16 * 3;
const CORE1_STACK_SLACK_BYTES: usize = 2_048;

#[test]
fn core1_stack_holds_watch_clone_two_frames_and_logo_sprite() {
    let needed = 2 * size_of::<SkyPanelState>()
        + 2 * size_of::<FrameBuffer>()
        + LOGO_SPRITE_BYTES
        + CORE1_STACK_SLACK_BYTES;
    assert!(
        CORE1_STACK_BYTES >= needed,
        "core1 stack {CORE1_STACK_BYTES} is smaller than sighting render need {needed}"
    );
}
