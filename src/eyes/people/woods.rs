//! How the ones of `art::bodies::woods` hold themselves.

use super::*;

/// The blade is heavy: it hangs low, and is never lifted over the head.
pub(super) fn sawyer(act: Act, share: f32, seconds: f32) -> Posture {
    let usual = walker(act, share, seconds);
    match act {
        Act::Wind => Posture {
            twist: 0.35,
            hands: holds([4.0, 40.0, -14.0], [-3.0, 38.0, 16.0]),
            ..usual
        },
        Act::Attack => Posture {
            twist: -0.3,
            hands: holds([2.0, 26.0, -16.0], [20.0, 28.0, 7.0]),
            ..usual
        },
        // The rush: bent over, with the blade before it.
        Act::Leap => Posture {
            sink: 4.0 + (seconds * 20.0).sin(),
            ahead: 3.0,
            nod: -0.6,
            hands: holds([-5.0, 24.0, -14.0], [21.0, 18.0, 4.0]),
            ..Posture::even(0.95, 0.0, 0.0, 0.0)
        },
        Act::Idle | Act::Walk | Act::Waiting => {
            let [left, right] = usual.hands;
            Posture {
                hands: [left, right + Vec3::new(3.0, 7.0, 3.0)],
                ..usual
            }
        }
        _ => usual,
    }
}

pub(super) fn icebound(act: Act, share: f32, seconds: f32) -> Posture {
    match act {
        // On its belly of ice.
        Act::Rush => Posture {
            sink: 11.0,
            ahead: 3.0,
            tilt: (seconds * 9.0).sin() * 0.1,
            nod: -0.7,
            hands: holds([6.0, 9.0, -20.0], [20.0, 11.0, 13.0]),
            ..Posture::even(1.15, 0.0, 0.0, 0.0)
        },
        Act::Idle | Act::Walk => {
            let usual = brute(act, share, seconds);
            let [left, right] = usual.hands;
            Posture {
                hands: [left, right + Vec3::new(4.0, 9.0, 3.0)],
                ..usual
            }
        }
        _ => brute(act, share, seconds),
    }
}

/// Both arms do the same, because both of them end in hands.
pub(super) fn drowned(act: Act, share: f32, seconds: f32) -> Posture {
    let usual = brute(act, share, seconds);
    if !matches!(act, Act::Wind | Act::Leap | Act::Attack) {
        return usual;
    }
    let [_, right] = usual.hands;
    Posture {
        twist: 0.0,
        hands: [Vec3::new(right.x, right.y, -right.z), right],
        ..usual
    }
}

/// It stands on four legs, so its front is never flat on the ground like that of the crawler.
pub(super) fn stalker(act: Act, share: f32, seconds: f32) -> Posture {
    let usual = crawler(act, share, seconds);
    Posture {
        lean: usual.lean.min(1.45) + 0.12,
        sink: usual.sink * 0.3,
        nod: usual.nod * 0.4,
        tilt: usual.tilt * 0.3,
        hands: usual.hands.map(|at| Vec3::new(at.x, at.y, at.z * 0.6)),
        ..usual
    }
}
