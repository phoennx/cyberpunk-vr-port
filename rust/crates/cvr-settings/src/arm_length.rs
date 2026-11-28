//! xr_arm_length_cm: how far each drawn hand is moved along its own axis, in centimetres. 0 (the default) keeps
//! the hand where the calibration puts it; a negative value pulls both hands back toward the wrists, so the drawn arms
//! end where the real hands do (two fingertips that touch in the room touch in the game, instead of the hands sliding
//! over each other); a positive one pushes them forward. cvr-rig vrik/arm.rs shift_hand_along_fingers applies it to
//! each controller's hand target, along the hand's wrist-to-knuckle axis. Kept here outside the mirrored LiveControls
//! structs so their layouts, which the C++ half checks by size, stay as they are: the settings poll writes it as it
//! reads vrport.ini (live_controls.rs), the overlay reads and writes it in place.
use core::sync::atomic::AtomicI32;
use core::sync::atomic::Ordering::Relaxed;

pub const MIN_CM: i32 = -15;
pub const MAX_CM: i32 = 10;

static LENGTH_CM: AtomicI32 = AtomicI32::new(0);

pub fn set_length_cm(cm: i32) {
    LENGTH_CM.store(cm.clamp(MIN_CM, MAX_CM), Relaxed);
}
pub fn length_cm() -> i32 {
    LENGTH_CM.load(Relaxed)
}
/// The shift along the controller's forward axis, in metres (negative: back toward the wrist).
pub fn length_m() -> f32 {
    length_cm() as f32 * 0.01
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_length_stays_between_minus_15_and_10_cm() {
        set_length_cm(-6);
        assert_eq!(length_cm(), -6);
        assert!((length_m() + 0.06).abs() < 1e-6);
        set_length_cm(-40);
        assert_eq!(length_cm(), MIN_CM);
        set_length_cm(40);
        assert_eq!(length_cm(), MAX_CM);
        set_length_cm(0);
    }
}
