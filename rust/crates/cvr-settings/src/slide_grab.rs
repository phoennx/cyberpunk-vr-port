//! xr_slide_grab_zone: the size of the zone in which the free hand takes a slide or a bolt, in percent of each weapon's
//! own radius (`previewRadius` in cvr-ffi mechanics/reload_data.json, 5 cm on most guns). 100 (the default) keeps the
//! tuned radii; up to 300 widens every gun's zone alike (cvr-ffi mechanics/reload_core.rs `slide_radius`). The same
//! factor widens the reach of the two-handed hold (xr_two_hand_radius, cvr-rig vrik/two_hand.rs `reach_radius`), which
//! is as hard to hit for the same reason; the ini key keeps its first name so saved settings carry over. Kept here
//! outside the mirrored LiveControls structs so their layouts, which the C++ half checks by size, stay as they are: the
//! settings poll writes it as it reads vrport.ini (live_controls.rs), the overlay reads and writes it in place.
use core::sync::atomic::AtomicI32;
use core::sync::atomic::Ordering::Relaxed;

pub const MIN_PERCENT: i32 = 100;
pub const MAX_PERCENT: i32 = 300;

static ZONE_PERCENT: AtomicI32 = AtomicI32::new(MIN_PERCENT);

pub fn set_zone_percent(percent: i32) {
    ZONE_PERCENT.store(percent.clamp(MIN_PERCENT, MAX_PERCENT), Relaxed);
}
pub fn zone_percent() -> i32 {
    ZONE_PERCENT.load(Relaxed)
}
/// The factor a weapon's slide radius is multiplied by (1.0 to 3.0).
pub fn zone_scale() -> f64 {
    f64::from(zone_percent()) / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_zone_stays_between_100_and_300_percent() {
        set_zone_percent(160);
        assert_eq!(zone_percent(), 160);
        assert!((zone_scale() - 1.6).abs() < 1e-9);
        set_zone_percent(20);
        assert_eq!(zone_percent(), MIN_PERCENT);
        set_zone_percent(900);
        assert_eq!(zone_percent(), MAX_PERCENT);
        set_zone_percent(MIN_PERCENT);
    }
}
