use sky_display::render_sky_frame as shared_render;
use sky_pico::render_sky_frame as pico_render;
use sky_protocol::{AircraftSighting, SkyPayload};

#[test]
fn pico_firmware_paints_the_same_inbound_frame_as_shared_sky_display() {
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    assert_eq!(pico_render(&payload, 0), shared_render(&payload, 0));
}
