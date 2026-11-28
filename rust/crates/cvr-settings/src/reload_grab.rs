//! xr_reload_trigger_grab: which control of the free hand takes a magazine and racks a slide or a bolt. Off (the
//! default, the port's behaviour so far): the grip, unless a weapon's own config says `grabWith = "trigger"` for its
//! slide. On: the trigger for both, so a grip squeezed near the gun is left to the two-hand hold and to the holsters
//! (cvr-ffi mechanics/reload_core.rs `trigger_grab`, read by reload_mag.rs and reload_frame.rs). Kept here outside the
//! mirrored LiveControls structs so their layouts, which the C++ half checks by size, stay as they are: the settings
//! poll writes it as it reads vrport.ini (live_controls.rs), the overlay reads and writes it in place.
use core::sync::atomic::AtomicBool;
use core::sync::atomic::Ordering::Relaxed;

static TRIGGER_GRAB: AtomicBool = AtomicBool::new(false);

pub fn set_trigger_grab(enabled: bool) {
    TRIGGER_GRAB.store(enabled, Relaxed);
}
pub fn trigger_grab() -> bool {
    TRIGGER_GRAB.load(Relaxed)
}
