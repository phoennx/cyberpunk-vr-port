//! The direct two-handed aim (xr_two_hand_direct, cvr_settings::two_hand_direct): the turn that brings the captured
//! hold's direction onto the support hand's, all of it, as other VR shooters anchor a long gun between the hands. Pure,
//! so it is tested here; vrik/two_hand.rs applies it to the weapon wrist.
use crate::math::{cross3, dot3, norm3, V3};
use cvr_body::cmath::atan2;

/// Below this, the hands are on top of each other or the hold has no length: no direction to follow.
const MIN_LEN_M: f32 = 1e-4;
/// The support hand straight behind the weapon hand: the turn's axis is undefined there.
const MAX_OPPOSED_DOT: f32 = -0.999;

/// The steer, in the weapon wrist's own frame: the axis and the angle that turn the hold's offset (`hold_off`, the
/// support wrist relative to the weapon wrist when the game holds the gun) onto `support`, the support hand relative
/// to the weapon hand, both in that frame. It is the shortest turn, so the weapon hand's roll about the line is kept.
/// None when either has no length or the hands point straight away from the hold.
pub fn direct_steer(hold_off: &V3, support: &V3) -> Option<(V3, f32)> {
    let mut from = *hold_off;
    let mut to = *support;
    if norm3(&mut from) < MIN_LEN_M || norm3(&mut to) < MIN_LEN_M {
        return None;
    }
    let dot = dot3(&from, &to);
    if dot <= MAX_OPPOSED_DOT {
        return None;
    }
    let mut axis = cross3(&from, &to);
    let sin = norm3(&mut axis);
    if sin < 1e-6 {
        // Already along the line: no turn, any axis.
        return Some(([0.0, 0.0, 1.0], 0.0));
    }
    Some((axis, atan2(sin, dot)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::quat_rotate_vec;
    use cvr_body::cmath::{cos, sin};

    fn turned(axis: &V3, angle: f32, v: &V3) -> V3 {
        let s = sin(angle * 0.5);
        quat_rotate_vec(&[axis[0] * s, axis[1] * s, axis[2] * s, cos(angle * 0.5)], v)
    }
    fn unit(v: V3) -> V3 {
        let mut u = v;
        norm3(&mut u);
        u
    }
    fn assert_near(a: &V3, b: &V3) {
        for k in 0..3 {
            assert!((a[k] - b[k]).abs() < 1e-4, "{a:?} != {b:?}");
        }
    }

    #[test]
    fn the_hold_is_turned_onto_the_support_hand_whatever_the_angle() {
        // A rifle's fore-end: the support wrist 35 cm ahead of the weapon wrist, a little low and to the left.
        let hold = [-0.04, 0.35, -0.06];
        for support in [
            [-0.04, 0.35, -0.06],  // as captured
            [-0.35, 0.02, -0.03],  // both hands side by side: the gun seen in profile, about 90 degrees
            [0.10, -0.30, 0.05],   // most of the way round, past what the leveraged steer allowed (60 degrees)
            [0.0, 0.20, 0.30],     // muzzle up
        ] {
            let (axis, angle) = direct_steer(&hold, &support).expect("a turn");
            assert_near(&turned(&axis, angle, &unit(hold)), &unit(support));
        }
    }

    #[test]
    fn side_by_side_hands_turn_the_gun_a_quarter() {
        let (axis, angle) = direct_steer(&[0.0, 0.35, 0.0], &[-0.30, 0.0, 0.0]).expect("a turn");
        assert!((angle - core::f32::consts::FRAC_PI_2).abs() < 1e-4);
        assert_near(&axis, &[0.0, 0.0, 1.0]);
    }

    #[test]
    fn no_direction_no_turn() {
        assert!(direct_steer(&[0.0; 3], &[0.0, 0.3, 0.0]).is_none());
        assert!(direct_steer(&[0.0, 0.3, 0.0], &[0.0; 3]).is_none());
        assert!(direct_steer(&[0.0, 0.3, 0.0], &[0.0, -0.3, 0.0]).is_none());
        let (_, angle) = direct_steer(&[0.0, 0.3, 0.0], &[0.0, 0.6, 0.0]).expect("aligned");
        assert_eq!(angle, 0.0);
    }
}
