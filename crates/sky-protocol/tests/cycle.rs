use sky_protocol::{cycle_index, MAX_CYCLE_AIRCRAFT};

#[test]
fn cycle_starts_at_the_closest_aircraft() {
    assert_eq!(cycle_index(0, MAX_CYCLE_AIRCRAFT), 0);
    assert_eq!(cycle_index(4, 3), 1);
    assert_eq!(cycle_index(8, 3), 2);
    assert_eq!(cycle_index(12, 3), 0);
}
