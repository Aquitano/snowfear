//! How those of the works and of the waste hold themselves. The numbers are half of those in
//! `assets/figures/paint/works.py`.

use super::*;

/// Both ladles hang down, go up before it pours or slams, and are thrown back when it charges.
pub(super) fn smelter(act: Act, share: f32, seconds: f32) -> Posture {
    let hangs = Posture {
        sink: 0.4 + (seconds * 1.6).sin() * 0.5,
        ..Posture::even(0.12, 9.0, 17.0, 23.0)
    };
    match act {
        Act::Walk => Posture { lean: 0.2, ..hangs },
        Act::Wind => {
            let lifts = Posture::even(-0.05, 7.0, 42.0, 22.0);
            let lifted = Posture {
                sink: 2.0,
                ahead: -2.0,
                ..Posture::even(-0.2, 3.0, 52.0, 19.0)
            };
            lifts.towards(lifted, share * 2.0)
        }
        Act::Attack => {
            let pours = Posture {
                sink: 3.0,
                ahead: 3.0,
                ..Posture::even(0.5, 25.0, 25.0, 13.0)
            };
            let slams = Posture {
                sink: 5.0,
                ahead: 3.6,
                ..Posture::even(0.7, 24.0, 12.0, 12.0)
            };
            pours.towards(slams, share * 2.0)
        }
        Act::Rush => Posture {
            sink: 2.0,
            ahead: 2.5,
            ..Posture::even(0.8, -4.0, 21.0, 24.0)
        },
        Act::Reel => {
            // Its load pulls it down on one side, and then on the other.
            let one = Posture {
                sink: 4.0,
                tilt: -0.3,
                twist: -0.2,
                hands: holds([2.0, 15.0, -26.0], [11.0, 12.0, 23.0]),
                ..Posture::even(0.3, 0.0, 0.0, 0.0)
            };
            let other = Posture {
                sink: 5.0,
                tilt: 0.3,
                twist: 0.2,
                hands: holds([11.0, 12.0, -23.0], [2.0, 15.0, 26.0]),
                ..Posture::even(0.36, 0.0, 0.0, 0.0)
            };
            sways(one, other, seconds, 4.0)
        }
        _ => brute_or(act, share, seconds, hangs),
    }
}

/// It stands quite still and looks up. Before stars fall both arms point at them.
pub(super) fn stargazer(act: Act, share: f32, seconds: f32) -> Posture {
    let looks = Posture {
        nod: -0.15 + (seconds * 0.6).sin() * 0.1,
        twist: (seconds * 0.45).sin() * 0.16,
        ..Posture::even(0.04, 6.0, 21.0, 11.0)
    };
    match act {
        Act::Walk | Act::Rush => Posture { lean: 0.1, ..looks },
        Act::Wind => {
            let calls = Posture {
                nod: -0.7,
                ..Posture::even(-0.1, 4.0, 60.0, 17.0)
            };
            let called = Posture {
                nod: -0.8,
                sink: -1.0,
                ..Posture::even(-0.12, 2.0, 66.0, 13.0)
            };
            calls.towards(called, share * 2.0)
        }
        Act::Attack => Posture {
            nod: 0.02,
            ..Posture::even(0.16, -5.0, 33.0, 18.0)
        },
        Act::Reel => Posture {
            nod: 0.7 + (seconds * 5.0).sin() * 0.12,
            tilt: (seconds * 3.0).sin() * 0.3,
            sink: 3.0,
            ..Posture::even(0.24, 4.0, 15.0, 15.0)
        },
        Act::Hit | Act::Leap | Act::Die | Act::Dead => walker(act, share, seconds),
        _ => looks,
    }
}

/// Like the others of its kind, but the basket bends its back.
pub(super) fn stoker(act: Act, share: f32, seconds: f32) -> Posture {
    let posture = walker(act, share, seconds);
    match act {
        Act::Die | Act::Dead | Act::Reel => posture,
        _ => Posture {
            lean: posture.lean + 0.28,
            sink: posture.sink + 1.5,
            ahead: posture.ahead - 1.5,
            ..posture
        },
    }
}

/// The rifle down along its side, and level when it aims.
pub(super) fn drifter(act: Act, share: f32, seconds: f32) -> Posture {
    let posture = shooter(act, share, seconds);
    match act {
        // It lets itself be carried off, bent forward.
        Act::Walk | Act::Rush => Posture {
            lean: 0.34,
            nod: 0.1,
            ..posture
        },
        _ => posture,
    }
}

fn brute_or(act: Act, share: f32, seconds: f32, idle: Posture) -> Posture {
    match act {
        Act::Hit | Act::Leap | Act::Die | Act::Dead => brute(act, share, seconds),
        _ => idle,
    }
}
