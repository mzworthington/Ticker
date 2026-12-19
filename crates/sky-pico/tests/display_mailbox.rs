use sky_pico::{render_panel, DisplayMailbox, SkyPanelState};
use sky_protocol::{AircraftSighting, SkyPayload};

#[test]
fn core0_publish_is_visible_to_core1_latest_without_blocking() {
    let mut mailbox = DisplayMailbox::new(SkyPanelState::empty_sky());
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());

    mailbox.publish(SkyPanelState::sighting(payload, 0));

    let latest = mailbox.latest();
    let frame = render_panel(&latest);
    assert!(frame
        .iter()
        .flatten()
        .any(|pixel| *pixel != matrix_display::Rgb8::BLACK));
}

#[test]
fn latest_keeps_prior_panel_until_core0_publishes_again() {
    let mut mailbox = DisplayMailbox::new(SkyPanelState::empty_sky());
    let mut payload = SkyPayload::empty_sky();
    let _ = payload.aircraft.push(AircraftSighting::example_inbound());
    mailbox.publish(SkyPanelState::sighting(payload, 0));
    let first = mailbox.latest();
    let second = mailbox.latest();
    assert_eq!(first, second);

    mailbox.publish(SkyPanelState::empty_sky());
    assert_eq!(mailbox.latest(), SkyPanelState::empty_sky());
}
