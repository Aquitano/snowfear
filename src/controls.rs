//! What each player wants to do, wherever it comes from. The rules read `Controls` and never a
//! device, so a player can sit at either half of a keyboard or hold a gamepad.

use bevy::prelude::*;

use crate::{gear::Gear, player::Player, run::Run};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Press {
    pub held: bool,
    /// Went down in this frame.
    pub just: bool,
}

impl Press {
    fn or(self, other: Press) -> Press {
        Press {
            held: self.held || other.held,
            just: self.just || other.just,
        }
    }
}

/// Something a player can press. What it is called depends on the device.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Use,
    Hit,
    Drop,
    Gear(Gear),
    Pause,
}

impl Button {
    const ALL: [Button; 7] = [
        Button::Use,
        Button::Hit,
        Button::Drop,
        Button::Gear(Gear::Flare),
        Button::Gear(Gear::FireCan),
        Button::Gear(Gear::BellLine),
        Button::Pause,
    ];
}

#[derive(Component, Clone, Default)]
pub struct Controls {
    /// Direction on the screen, x right and y up.
    pub walk: Vec2,
    pub grab: Press,
    pub hit: Press,
    pub drop: Press,
    /// One for each kind of gear, in the order of `Gear::ALL`.
    pub gear: [Press; 3],
    pub confirm: bool,
    /// Closes a menu.
    pub cancel: bool,
    /// Opens the pause page, or closes whatever is open.
    pub pause: bool,
    /// Moves the menu cursor, 1 is right and down.
    pub step: IVec2,
    pub digit: Option<usize>,
    pub device: Device,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Device {
    #[default]
    Keyboard,
    LeftHalf,
    RightHalf,
    Pad,
}

impl Device {
    /// What to press for walking.
    pub fn walk_name(self) -> &'static str {
        match self {
            Device::Keyboard | Device::LeftHalf => "WASD",
            Device::RightHalf => "ARROWS",
            Device::Pad => "STICK",
        }
    }

    /// What a button is called on screen.
    pub fn name(self, button: Button) -> &'static str {
        match self {
            Device::Keyboard | Device::LeftHalf => match button {
                Button::Use => "E",
                Button::Hit => "SPACE",
                Button::Drop => "Q",
                Button::Gear(Gear::Flare) => "F",
                Button::Gear(Gear::FireCan) => "R",
                Button::Gear(Gear::BellLine) => "G",
                Button::Pause => "ESC",
            },
            Device::RightHalf => match button {
                Button::Use => "L",
                Button::Hit => "K",
                Button::Drop => "P",
                Button::Gear(Gear::Flare) => "O",
                Button::Gear(Gear::FireCan) => "I",
                Button::Gear(Gear::BellLine) => "U",
                Button::Pause => "ESC",
            },
            Device::Pad => match button {
                Button::Use => "A",
                Button::Hit => "X",
                Button::Drop => "B",
                Button::Gear(Gear::Flare) => "Y",
                Button::Gear(Gear::FireCan) => "RB",
                Button::Gear(Gear::BellLine) => "LB",
                Button::Pause => "START",
            },
        }
    }

    /// The key a click on the picture of the button stands for. The letters of the second
    /// player are in the same place on every Latin keyboard. A French one moves W, A and Q.
    pub fn key(self, button: Button) -> Option<KeyCode> {
        let key = match self {
            Device::Keyboard | Device::LeftHalf => match button {
                Button::Use => KeyCode::KeyE,
                Button::Hit => KeyCode::Space,
                Button::Drop => KeyCode::KeyQ,
                Button::Gear(Gear::Flare) => KeyCode::KeyF,
                Button::Gear(Gear::FireCan) => KeyCode::KeyR,
                Button::Gear(Gear::BellLine) => KeyCode::KeyG,
                Button::Pause => KeyCode::Escape,
            },
            Device::RightHalf => match button {
                Button::Use => KeyCode::KeyL,
                Button::Hit => KeyCode::KeyK,
                Button::Drop => KeyCode::KeyP,
                Button::Gear(Gear::Flare) => KeyCode::KeyO,
                Button::Gear(Gear::FireCan) => KeyCode::KeyI,
                Button::Gear(Gear::BellLine) => KeyCode::KeyU,
                Button::Pause => KeyCode::Escape,
            },
            Device::Pad => return None,
        };
        Some(key)
    }

    /// Up, down, left and right.
    fn walk_keys(self) -> [&'static [KeyCode]; 4] {
        match self {
            Device::LeftHalf => [
                &[KeyCode::KeyW],
                &[KeyCode::KeyS],
                &[KeyCode::KeyA],
                &[KeyCode::KeyD],
            ],
            Device::RightHalf => [
                &[KeyCode::ArrowUp],
                &[KeyCode::ArrowDown],
                &[KeyCode::ArrowLeft],
                &[KeyCode::ArrowRight],
            ],
            Device::Keyboard | Device::Pad => [
                &[KeyCode::KeyW, KeyCode::ArrowUp],
                &[KeyCode::KeyS, KeyCode::ArrowDown],
                &[KeyCode::KeyA, KeyCode::ArrowLeft],
                &[KeyCode::KeyD, KeyCode::ArrowRight],
            ],
        }
    }
}

fn pad_button(button: Button) -> GamepadButton {
    match button {
        Button::Use => GamepadButton::South,
        Button::Hit => GamepadButton::West,
        Button::Drop => GamepadButton::East,
        Button::Gear(Gear::Flare) => GamepadButton::North,
        Button::Gear(Gear::FireCan) => GamepadButton::RightTrigger,
        Button::Gear(Gear::BellLine) => GamepadButton::LeftTrigger,
        Button::Pause => GamepadButton::Start,
    }
}

const DIGITS: [KeyCode; 6] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
];
const STICK_REST: f32 = 0.35;

/// Which gamepad belongs to which of two players. A pad that drops out keeps its place, so nobody
/// finds themselves in the other coat when a battery is empty.
#[derive(Resource, Default)]
pub struct Seats(Vec<(Entity, usize)>);

impl Seats {
    /// Gives every new pad to the player with fewer of them. The first one goes to the second
    /// player, so that one gamepad is enough for both to have room.
    fn seat(&mut self, connected: &[Entity]) {
        for pad in connected {
            if self.of(*pad).is_some() {
                continue;
            }
            let pads_of = |who: usize| {
                let own =
                    |(pad, owner): &&(Entity, usize)| *owner == who && connected.contains(pad);
                self.0.iter().filter(own).count()
            };
            let who = usize::from(pads_of(1) <= pads_of(0));
            self.0.push((*pad, who));
        }
    }

    fn of(&self, pad: Entity) -> Option<usize> {
        let seat = self.0.iter().find(|(other, _)| *other == pad);
        seat.map(|(_, who)| *who)
    }
}

pub fn read_controls(
    keyboard: Res<ButtonInput<KeyCode>>,
    pads: Query<(Entity, &Gamepad)>,
    run: Res<Run>,
    mut seats: ResMut<Seats>,
    mut players: Query<(&Player, &mut Controls)>,
) {
    let together = run.is_together();
    if together {
        let connected: Vec<Entity> = pads.iter().map(|(pad, _)| pad).collect();
        seats.seat(&connected);
    }
    for (player, mut controls) in &mut players {
        let half = match (together, player.who) {
            (false, _) => Device::Keyboard,
            (true, 0) => Device::LeftHalf,
            (true, _) => Device::RightHalf,
        };
        // Alone, every device is yours.
        let own_pads: Vec<&Gamepad> = pads
            .iter()
            .filter(|(pad, _)| !together || seats.of(*pad) == Some(player.who))
            .map(|(_, pad)| pad)
            .collect();

        let typed = from_keyboard(&keyboard, half);
        let mut wanted = typed.clone();
        let mut on_pad = false;
        for pad in &own_pads {
            let pressed = from_pad(pad);
            on_pad |= pressed.is_active() || pressed.pause;
            wanted = wanted.merge(pressed);
        }
        // A stick has no moment at which it goes down, so the menu cursor moves when it leaves rest.
        if on_pad && typed.walk == Vec2::ZERO {
            let now = wanted.walk;
            let was_at_rest = controls.walk.abs().max_element() < 0.5;
            wanted.step = match was_at_rest && now.abs().max_element() >= 0.5 {
                true if now.x.abs() > now.y.abs() => IVec2::new(now.x.signum() as i32, 0),
                true => IVec2::new(0, -now.y.signum() as i32),
                false => IVec2::ZERO,
            };
        }
        // Two players share the Escape key, so it does not tell whose hands are on the keyboard.
        let typing = typed.is_active() || !together && typed.pause;
        wanted.device = if on_pad {
            Device::Pad
        } else if typing || own_pads.is_empty() {
            half
        } else if controls.device == Device::Keyboard && together {
            // Nothing pressed yet. Whoever has a gamepad will want to read its buttons.
            Device::Pad
        } else {
            controls.device
        };
        *controls = wanted;
    }
}

impl Controls {
    pub fn press(&self, button: Button) -> Press {
        match button {
            Button::Use => self.grab,
            Button::Hit => self.hit,
            Button::Drop => self.drop,
            Button::Gear(gear) => self.gear[gear as usize],
            Button::Pause => Press {
                held: self.pause,
                just: self.pause,
            },
        }
    }

    /// What the player calls a button right now.
    pub fn name(&self, button: Button) -> &'static str {
        self.device.name(button)
    }

    /// Whether anything but the pause button is down.
    fn is_active(&self) -> bool {
        let is_down = |button: &Button| *button != Button::Pause && self.press(*button).held;
        self.walk != Vec2::ZERO || Button::ALL.iter().any(is_down)
    }

    fn merge(self, other: Controls) -> Controls {
        let mut gear = self.gear;
        for (own, more) in gear.iter_mut().zip(other.gear) {
            *own = own.or(more);
        }
        Controls {
            walk: if other.walk == Vec2::ZERO {
                self.walk
            } else {
                other.walk
            },
            grab: self.grab.or(other.grab),
            hit: self.hit.or(other.hit),
            drop: self.drop.or(other.drop),
            gear,
            confirm: self.confirm || other.confirm,
            cancel: self.cancel || other.cancel,
            pause: self.pause || other.pause,
            ..self
        }
    }
}

/// Both halves have the number keys and Escape.
fn from_keyboard(keyboard: &ButtonInput<KeyCode>, half: Device) -> Controls {
    let press = |button: Button| {
        let key = half.key(button);
        Press {
            // A click on a key cap can be over within one frame.
            held: key.is_some_and(|key| keyboard.pressed(key) || keyboard.just_pressed(key)),
            just: key.is_some_and(|key| keyboard.just_pressed(key)),
        }
    };
    let [up, down, left, right] = half.walk_keys();
    let held = |keys: &[KeyCode]| keyboard.any_pressed(keys.iter().copied()) as i32;
    let went_down = |keys: &[KeyCode]| keyboard.any_just_pressed(keys.iter().copied()) as i32;
    let enter = Press {
        held: half != Device::LeftHalf && keyboard.pressed(KeyCode::Enter),
        just: half != Device::LeftHalf && keyboard.just_pressed(KeyCode::Enter),
    };
    // Next to the arrows there is no better key than Enter. Alone, it only confirms.
    let grab = match half {
        Device::RightHalf => press(Button::Use).or(enter),
        _ => press(Button::Use),
    };
    let escape = press(Button::Pause).just;
    Controls {
        walk: IVec2::new(held(right) - held(left), held(up) - held(down)).as_vec2(),
        grab,
        hit: press(Button::Hit),
        drop: press(Button::Drop),
        gear: Gear::ALL.map(|gear| press(Button::Gear(gear))),
        step: IVec2::new(
            went_down(right) - went_down(left),
            went_down(down) - went_down(up),
        ),
        confirm: grab.just || enter.just,
        cancel: escape,
        pause: escape,
        digit: DIGITS
            .iter()
            .position(|digit| keyboard.just_pressed(*digit)),
        ..default()
    }
}

fn from_pad(pad: &Gamepad) -> Controls {
    let press = |button: Button| Press {
        held: pad.pressed(pad_button(button)),
        just: pad.just_pressed(pad_button(button)),
    };
    let stick = pad.left_stick() + pad.dpad();
    let start = press(Button::Pause).just;
    Controls {
        walk: if stick.length() > STICK_REST {
            stick
        } else {
            Vec2::ZERO
        },
        grab: press(Button::Use),
        hit: press(Button::Hit),
        drop: press(Button::Drop),
        gear: Gear::ALL.map(|gear| press(Button::Gear(gear))),
        confirm: press(Button::Use).just,
        cancel: start || press(Button::Drop).just,
        pause: start,
        ..default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gamepad_stays_with_its_player() {
        let mut world = World::new();
        let [first, second, third] = [(); 3].map(|()| world.spawn_empty().id());
        let mut seats = Seats::default();
        let mut owners = |connected: &[Entity]| {
            seats.seat(connected);
            [first, second, third].map(|pad| seats.of(pad))
        };
        assert_eq!(owners(&[first]), [Some(1), None, None]);
        assert_eq!(owners(&[first, second]), [Some(1), Some(0), None]);
        assert_eq!(owners(&[second]), [Some(1), Some(0), None]);
        // Somebody picks up another one instead of the empty one.
        assert_eq!(owners(&[second, third]), [Some(1), Some(0), Some(1)]);
    }

    #[test]
    fn the_halves_of_the_keyboard_share_no_key() {
        let all = |device: Device| {
            let buttons = Button::ALL
                .into_iter()
                .filter(|button| *button != Button::Pause)
                .filter_map(|button| device.key(button));
            device
                .walk_keys()
                .concat()
                .into_iter()
                .chain(buttons)
                .collect::<Vec<_>>()
        };
        let right = all(Device::RightHalf);
        assert!(!right.contains(&KeyCode::KeyM), "M is for the sound");
        assert!(all(Device::LeftHalf).iter().all(|key| !right.contains(key)));
    }
}
