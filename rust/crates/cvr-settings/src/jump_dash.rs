//! xr_swap_jump_dash: which control jumps and which dashes on foot. Off (the default, the port's behaviour so far): A
//! jumps and the right stick pushed fully up dashes (a short pad-B pulse). On: the stick pushed up jumps (pad A, held
//! as long as the stick stays at the stop, so a held or double jump still works) and A dashes in the direction of the
//! left stick (cvr-rig vrik/xinput.rs, the dash block). The game has no controller binding for either -- the port makes
//! both pads itself -- so this is the only way to trade them. Kept here outside the mirrored LiveControls structs so
//! their layouts, which the C++ half checks by size, stay as they are: the settings poll writes it as it reads
//! vrport.ini (live_controls.rs), the overlay reads and writes it in place.
use core::sync::atomic::AtomicBool;
use core::sync::atomic::Ordering::Relaxed;

static SWAP: AtomicBool = AtomicBool::new(false);

pub fn set_swap(enabled: bool) {
    SWAP.store(enabled, Relaxed);
}
pub fn swap() -> bool {
    SWAP.load(Relaxed)
}
