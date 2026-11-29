//! xr_hand_smoothing: one scale, in percent, on the hand filter's lag for every weapon class at once (cvr-xr
//! publish.rs, Filters::smooth). The filter follows each controller at a rate per class (xr_hand_lerp_speed, _pistol,
//! _rifle, _shotgun, _sniper, _melee), its lag about 1 / rate; this divides each rate by the scale, so 100 (the
//! default) keeps the port's per-class tuning as it is, 50 halves every lag, 0 turns the filter off and 200 doubles
//! it. The per-class keys stay in vrport.ini for whoever tunes them one by one. Kept here outside the mirrored
//! LiveControls structs so their layouts, which the C++ half checks by size, stay as they are: the settings poll
//! writes it as it reads vrport.ini (live_controls.rs), the overlay reads and writes it.
use core::sync::atomic::AtomicU32;
use core::sync::atomic::Ordering::Relaxed;

pub const DEFAULT_PERCENT: f32 = 100.0;
pub const MAX_PERCENT: f32 = 200.0;

/// The percent's f32 bits (100.0).
static PERCENT: AtomicU32 = AtomicU32::new(0x42C8_0000);

/// Clamped to 0..=200; a value that is not a number keeps the default.
pub fn set_percent(percent: f32) {
    let p = if percent.is_finite() { percent.clamp(0.0, MAX_PERCENT) } else { DEFAULT_PERCENT };
    PERCENT.store(p.to_bits(), Relaxed);
}
pub fn percent() -> f32 {
    f32::from_bits(PERCENT.load(Relaxed))
}

/// The filter's rate for a class `rate` at `percent`: the lag scales with the percent, so the rate by its inverse.
/// 0 percent (or a rate already 0) is 0, which the filter reads as "follow the controller as it is".
pub fn scaled_rate(rate: f32, percent: f32) -> f32 {
    if !(percent > 0.0) || !(rate > 0.0) {
        return 0.0;
    }
    rate * (DEFAULT_PERCENT / percent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_keeps_the_rate() {
        assert_eq!(f32::from_bits(0x42C8_0000), DEFAULT_PERCENT);
        assert_eq!(scaled_rate(10.0, DEFAULT_PERCENT), 10.0);
        assert_eq!(scaled_rate(25.0, DEFAULT_PERCENT), 25.0);
    }

    #[test]
    fn less_smoothing_is_a_faster_rate() {
        assert_eq!(scaled_rate(10.0, 50.0), 20.0);
        assert_eq!(scaled_rate(20.0, 200.0), 10.0);
    }

    #[test]
    fn zero_turns_the_filter_off() {
        assert_eq!(scaled_rate(25.0, 0.0), 0.0);
        assert_eq!(scaled_rate(0.0, 100.0), 0.0);
        assert_eq!(scaled_rate(25.0, f32::NAN), 0.0);
    }

    #[test]
    fn the_setting_is_clamped() {
        set_percent(500.0);
        assert_eq!(percent(), MAX_PERCENT);
        set_percent(-3.0);
        assert_eq!(percent(), 0.0);
        set_percent(f32::NAN);
        assert_eq!(percent(), DEFAULT_PERCENT);
        set_percent(DEFAULT_PERCENT);
    }
}
