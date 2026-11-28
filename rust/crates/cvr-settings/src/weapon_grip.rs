//! xr_weapon_hold_grip: how the drawing hand keeps its weapon. Off (the default, the port's behaviour so far): a grip
//! squeezed at a holster draws the weapon and it stays in the hand until it is put back. On: the weapon stays only
//! while that grip is held, and opening the hand puts it away (cvr-ffi mechanics/holster.rs, HoldGrip). Kept here
//! outside the mirrored LiveControls structs so their layouts, which the C++ half checks by size, stay as they are:
//! the settings poll writes it as it reads vrport.ini (live_controls.rs), the overlay reads and writes it in place.
use core::sync::atomic::AtomicBool;
use core::sync::atomic::Ordering::Relaxed;

static HOLD_TO_KEEP: AtomicBool = AtomicBool::new(false);

pub fn set_hold_to_keep(enabled: bool) {
    HOLD_TO_KEEP.store(enabled, Relaxed);
}
pub fn hold_to_keep() -> bool {
    HOLD_TO_KEEP.load(Relaxed)
}
