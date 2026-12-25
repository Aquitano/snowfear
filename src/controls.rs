//! What the player does. The rules read `Controls` and never the keyboard or the mouse, so it makes no
//! difference to them at which computer somebody sits.

use bevy::prelude::*;

use crate::{hud::pointer::Pointer, menu::Mouse, mouse::Cursor};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Press {
    pub held: bool,
    /// Went down in this step.
    pub just: bool,
}

/// Something the player can press.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    /// The left button on something that can be used.
    Use,
    /// The left button anywhere else: whatever is in the hand.
    Fire,
    /// Strikes with the bar. Takes back what is about to be put down.
    Hit,
    Dash,
    /// Loads the gun. Turns what is about to be put down.
    Reload,
    /// The page with everything that can be made.
    Craft,
    Flare,
    Pack,
}

impl Button {
    /// What is written on its key. The mouse has a picture instead.
    pub fn name(self) -> &'static str {
        match self {
            Button::Use | Button::Fire | Button::Hit => "",
            Button::Dash => "SPACE",
            Button::Reload => "R",
            Button::Craft => "E",
            Button::Flare => "F",
            Button::Pack => "TAB",
        }
    }

    pub fn press(self) -> Physical {
        match self {
            Button::Use | Button::Fire => Physical::Mouse(MouseButton::Left),
            Button::Hit => Physical::Mouse(MouseButton::Right),
            _ => Physical::Key(KEYS[self as usize][0]),
        }
    }
}

/// What a finger is on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Physical {
    Key(KeyCode),
    Mouse(MouseButton),
}

/// Each line is one bit of an `Input`, in the order of `Button`. The mouse has the first three.
const KEYS: [&[KeyCode]; 17] = [
    &[],
    &[],
    &[],
    &[KeyCode::Space],
    &[KeyCode::KeyR],
    &[KeyCode::KeyE],
    &[KeyCode::KeyF],
    &[KeyCode::Tab],
    &[KeyCode::KeyW, KeyCode::ArrowUp],
    &[KeyCode::KeyS, KeyCode::ArrowDown],
    &[KeyCode::KeyA, KeyCode::ArrowLeft],
    &[KeyCode::KeyD, KeyCode::ArrowRight],
    &[KeyCode::Escape],
    &[KeyCode::Enter],
    &[KeyCode::Digit1],
    &[KeyCode::Digit2],
    &[KeyCode::Digit3],
];
/// The left button is there twice, once for each of the things it can mean.
const MOUSE: [MouseButton; 3] = [MouseButton::Left, MouseButton::Left, MouseButton::Right];
const MOUSE_BITS: u32 = 0b111;
const BUTTONS: usize = 8;
const WALK: usize = BUTTONS;
const PAUSE: usize = WALK + 4;
const ENTER: usize = PAUSE + 1;
const DIGITS: std::ops::Range<usize> = ENTER + 1..KEYS.len();

/// Everything that is down during one step.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Input(u32);

impl Input {
    fn of(keyboard: &ButtonInput<KeyCode>, buttons: &ButtonInput<MouseButton>) -> Self {
        let keys = KEYS.iter().enumerate().map(|(bit, keys)| {
            // A tap can be over within one frame.
            let is_down = keyboard.any_pressed(keys.iter().copied())
                || keyboard.any_just_pressed(keys.iter().copied());
            u32::from(is_down) << bit
        });
        let mouse = MOUSE.into_iter().enumerate().map(|(bit, button)| {
            let is_down = buttons.pressed(button) || buttons.just_pressed(button);
            u32::from(is_down) << bit
        });
        Self(keys.chain(mouse).fold(0, |all, bit| all | bit))
    }

    fn has(self, bit: usize) -> bool {
        self.0 >> bit & 1 == 1
    }
}

/// Everything somebody does in one step, small enough to send to the other computer.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Deeds {
    input: Input,
    mouse: Mouse,
    cursor: Cursor,
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
impl Deeds {
    pub const LENGTH: usize = 11;

    pub fn write(self) -> [u8; Self::LENGTH] {
        let mut bytes = [0; Self::LENGTH];
        let Mouse {
            row,
            clicked,
            beside,
            on_a_key,
        } = self.mouse;
        let row = row.map_or(0, |row| row as u16 + 1);
        let flags = [clicked, beside, on_a_key, self.cursor.0.is_some()];
        let flags = flags
            .iter()
            .rev()
            .fold(0, |all, it| all << 1 | u8::from(*it));
        let [x, y] = self.cursor.0.unwrap_or_default();
        bytes[..4].copy_from_slice(&self.input.0.to_le_bytes());
        bytes[4..6].copy_from_slice(&row.to_le_bytes());
        bytes[6] = flags;
        bytes[7..9].copy_from_slice(&x.to_le_bytes());
        bytes[9..].copy_from_slice(&y.to_le_bytes());
        bytes
    }

    pub fn read(bytes: [u8; Self::LENGTH]) -> Self {
        let [a, b, c, d, row_a, row_b, flags, x_a, x_b, y_a, y_b] = bytes;
        let flag = |bit: u8| flags >> bit & 1 == 1;
        let cursor = [
            i16::from_le_bytes([x_a, x_b]),
            i16::from_le_bytes([y_a, y_b]),
        ];
        Self {
            input: Input(u32::from_le_bytes([a, b, c, d])),
            mouse: Mouse {
                row: u16::from_le_bytes([row_a, row_b])
                    .checked_sub(1)
                    .map(usize::from),
                clicked: flag(0),
                beside: flag(1),
                on_a_key: flag(2),
            },
            cursor: Cursor(flag(3).then_some(cursor)),
        }
    }

    #[cfg(test)]
    pub fn any(rng: &mut fastrand::Rng) -> Self {
        Self {
            input: Input(rng.u32(..)),
            mouse: Mouse {
                row: Some(rng.usize(..300)),
                clicked: true,
                beside: rng.bool(),
                on_a_key: rng.bool(),
            },
            cursor: Cursor(Some([rng.i16(..), rng.i16(..)])),
        }
    }
}

/// What the player has pressed since the last step. Several frames can pass until the next one, or
/// none.
#[derive(Resource, Default)]
pub struct Fingers {
    down: Input,
    since_last_step: Input,
    mouse: Mouse,
    cursor: Cursor,
}

impl Fingers {
    pub fn take(&mut self) -> Deeds {
        Deeds {
            input: Input(self.down.0 | std::mem::take(&mut self.since_last_step).0),
            mouse: std::mem::take(&mut self.mouse),
            cursor: self.cursor,
        }
    }
}

pub fn read_hands(
    keyboard: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    pointer: Res<Pointer>,
    mouse: Res<Mouse>,
    cursor: Res<Cursor>,
    mut fingers: ResMut<Fingers>,
) {
    fingers.cursor = *cursor;
    let mut down = Input::of(&keyboard, &buttons);
    if pointer.is_taken() {
        down.0 &= !MOUSE_BITS;
    }
    fingers.down = down;
    fingers.since_last_step.0 |= down.0;
    // A click belongs to the place where it happened, wherever the mouse goes after it.
    if !fingers.mouse.clicked && (mouse.clicked || mouse.row.is_some()) {
        fingers.mouse = *mouse;
    }
}

#[derive(Resource, Clone, Default, Debug)]
pub struct Controls {
    /// Direction on the screen, x right and y up.
    pub walk: Vec2,
    presses: [Press; BUTTONS],
    pub confirm: bool,
    /// Opens the pause page, or closes whatever is open.
    pub pause: bool,
    /// Moves the menu cursor down.
    pub step: i32,
    /// Turns to the page on the right, or on the left.
    pub turn: i32,
    pub digit: Option<usize>,
    pub mouse: Mouse,
    pub cursor: Cursor,
    /// What the left button is for, from the moment it goes down until it comes up.
    left_is_for: Option<Button>,
    /// Has done its work and has to come up before it does anything else.
    spent: Input,
    last: Input,
}

impl Controls {
    pub fn of(&self, button: Button) -> Press {
        let is_the_other = matches!(button, Button::Use | Button::Fire)
            && self.left_is_for.is_some_and(|purpose| purpose != button);
        if is_the_other || self.spent.has(button as usize) {
            return Press::default();
        }
        self.presses[button as usize]
    }

    /// Whether the feet want to go somewhere or something has just been pressed.
    pub fn is_anything_new(&self) -> bool {
        self.walk != Vec2::ZERO || self.pause || self.presses.iter().any(|press| press.just)
    }

    /// Whether the left button is down and nobody has said yet what it is for.
    pub fn is_left_undecided(&self) -> bool {
        self.left_is_for.is_none() && self.of(Button::Use).held
    }

    /// Says what the left button is for, as long as it stays down.
    pub fn take_left_for(&mut self, purpose: Button) {
        self.left_is_for = Some(purpose);
    }

    /// Only the feet are free.
    pub fn only_walk(&mut self) {
        self.presses = default();
        (self.confirm, self.pause, self.digit) = (false, false, None);
    }

    /// Lies there and can only wait, or read the page of the pause.
    pub fn lie_still(&mut self) {
        let is_paused = self.pause;
        self.only_walk();
        (self.walk, self.pause) = (Vec2::ZERO, is_paused);
    }

    pub fn is_firing(&self) -> bool {
        self.left_is_for == Some(Button::Fire) && self.of(Button::Fire).held
    }

    /// A click that is not on something that presses a key.
    pub fn clicks_beside_keys(&self) -> bool {
        self.mouse.clicked && !self.mouse.on_a_key
    }

    /// Takes the button away from everything until it goes down again.
    pub fn spend(&mut self, button: Button) {
        self.spent.0 |= 1 << button as usize;
    }

    pub fn next(&self, deeds: Deeds) -> Self {
        let Deeds {
            input,
            mouse,
            cursor,
        } = deeds;
        let went_down = |bit: usize| input.has(bit) && !self.last.has(bit);
        let [up, down, left, right] =
            [0, 1, 2, 3].map(|bit| f32::from(u8::from(input.has(WALK + bit))));
        Self {
            walk: Vec2::new(right - left, up - down),
            presses: std::array::from_fn(|bit| Press {
                held: input.has(bit),
                just: went_down(bit),
            }),
            confirm: went_down(Button::Craft as usize) || went_down(ENTER),
            pause: went_down(PAUSE),
            step: i32::from(went_down(WALK + 1)) - i32::from(went_down(WALK)),
            turn: i32::from(went_down(WALK + 3)) - i32::from(went_down(WALK + 2)),
            digit: DIGITS.into_iter().position(went_down),
            mouse,
            cursor,
            left_is_for: self
                .left_is_for
                .filter(|_| input.has(Button::Use as usize) && !went_down(Button::Use as usize)),
            spent: Input(self.spent.0 & input.0),
            last: input,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_between_two_steps_is_not_lost() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Pointer>()
            .init_resource::<Mouse>()
            .init_resource::<Cursor>()
            .init_resource::<Fingers>()
            .add_systems(Update, read_hands);
        let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keyboard.press(KeyCode::KeyE);
        app.update();
        let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keyboard.release(KeyCode::KeyE);
        keyboard.clear();
        app.update();
        let mut fingers = app.world_mut().resource_mut::<Fingers>();
        let pressed = Controls::default().next(fingers.take());
        assert!(pressed.of(Button::Craft).just && pressed.confirm);
        let released = pressed.next(fingers.take());
        assert!(!released.of(Button::Craft).held && !released.confirm);
    }

    #[test]
    fn a_button_that_went_down_for_work_never_fires() {
        let left = || Deeds {
            input: Input(0b11),
            ..default()
        };
        let mut controls = Controls::default().next(left());
        controls.take_left_for(Button::Use);
        let controls = controls.next(left());
        assert!(controls.of(Button::Use).held && !controls.of(Button::Fire).held);
        let up = controls.next(Deeds::default());
        let mut controls = up.next(left());
        controls.take_left_for(Button::Fire);
        assert!(controls.of(Button::Fire).just && !controls.of(Button::Use).held);
    }
}
