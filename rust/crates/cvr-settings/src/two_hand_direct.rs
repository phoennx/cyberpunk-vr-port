//! xr_two_hand_direct: how a long gun held in both hands is aimed. Off (the default, the port's behaviour so far): the
//! weapon hand's controller aims and the support hand only adds a steer, scaled by the hold's leverage, low-passed and
//! capped (xr_two_hand_aim, cvr-rig vrik/two_hand.rs). On: rifles, shotguns and precision rifles point along the line
//! from the weapon hand to the support hand, all of it at once, as in other VR shooters; the weapon hand keeps the
//! roll. Kept here outside the mirrored LiveControls structs so their layouts, which the C++ half checks by size, stay
//! as they are: the settings poll writes it as it reads vrport.ini (live_controls.rs), the overlay reads and writes it.
use core::sync::atomic::AtomicBool;
use core::sync::atomic::Ordering::Relaxed;

static DIRECT: AtomicBool = AtomicBool::new(false);

pub fn set_enabled(enabled: bool) {
    DIRECT.store(enabled, Relaxed);
}
pub fn enabled() -> bool {
    DIRECT.load(Relaxed)
}
