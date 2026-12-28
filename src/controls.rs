//! What the player does. The rules read `Controls` and never the keyboard or the mouse, so it makes no
//! difference to them at which computer somebody sits.

use bevy::prelude::*;

use crate::{
    eyes::Heading, hud::pointer::Pointer, menu::Mouse, mouse::Cursor, route_table::ShownTable,
};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Press {
    pub held: bool,
    /// Went down in this step.
    pub just: bool,
}

/// Something the player can press.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    /// Whatever one stands at or points at: doors, the stove, chests, a friend who lies there.
    Use,
    /// Whatever is in the hand. Puts down what is held up.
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
    Whistle,
}

impl Button {
    /// What is written on its key. The mouse has a picture instead.
    pub fn name(self) -> &'static str {
        match self {
            Button::Fire | Button::Hit => "",
            Button::Use => "E",
            Button::Dash => "SPACE",
            Button::Reload => "R",
            Button::Craft => "Q",
            Button::Flare => "F",
            Button::Pack => "TAB",
            Button::Whistle => "H",
        }
    }

    pub fn press(self) -> Physical {
        match self {
            Button::Fire => Physical::Mouse(MouseButton::Left),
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

/// Each line is one bit of an `Input`, in the order of `Button`. The mouse has the second and the third.
const KEYS: [&[KeyCode]; 21] = [
    &[KeyCode::KeyE],
    &[],
    &[],
    &[KeyCode::Space],
    &[KeyCode::KeyR],
    &[KeyCode::KeyQ],
    &[KeyCode::KeyF],
    &[KeyCode::Tab],
    &[KeyCode::KeyH],
    &[KeyCode::KeyW, KeyCode::ArrowUp],
    &[KeyCode::KeyS, KeyCode::ArrowDown],
    &[KeyCode::KeyA, KeyCode::ArrowLeft],
    &[KeyCode::KeyD, KeyCode::ArrowRight],
    &[KeyCode::Escape],
    &[KeyCode::Enter],
    &[KeyCode::Digit1],
    &[KeyCode::Digit2],
    &[KeyCode::Digit3],
    &[KeyCode::KeyC],
    &[KeyCode::KeyX],
    &[KeyCode::Digit4],
];
const MOUSE: [(Button, MouseButton); 2] = [
    (Button::Fire, MouseButton::Left),
    (Button::Hit, MouseButton::Right),
];
const MOUSE_BITS: u32 = 0b110;
const BUTTONS: usize = 9;
const WALK: usize = BUTTONS;
const FEET: u32 = 0b1111 << WALK;
const PAUSE: usize = WALK + 4;
const ENTER: usize = PAUSE + 1;
const DIGITS: std::ops::Range<usize> = ENTER + 1..ENTER + 4;
// Append to the wire format so the existing controls keep their bit positions.
const TOOL: usize = DIGITS.end;
const CHANGE_TOOL: usize = TOOL + 1;
const FOURTH_DIGIT: usize = CHANGE_TOOL + 1;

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
        let mouse = MOUSE.into_iter().map(|(bit, button)| {
            let is_down = buttons.pressed(button) || buttons.just_pressed(button);
            u32::from(is_down) << bit as usize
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
    heading: Heading,
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
impl Deeds {
    pub const LENGTH: usize = 12;

    /// The same keys for one more step, but a click is only one.
    pub fn held(mut self) -> Self {
        self.mouse.clicked = false;
        self
    }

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
        bytes[9..11].copy_from_slice(&y.to_le_bytes());
        bytes[11] = self.heading.0;
        bytes
    }

    pub fn read(bytes: [u8; Self::LENGTH]) -> Self {
        let [a, b, c, d, row_a, row_b, flags, x_a, x_b, y_a, y_b, heading] = bytes;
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
            heading: Heading(heading),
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
            heading: Heading(rng.u8(..)),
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
    heading: Heading,
}

impl Fingers {
    pub fn take(&mut self) -> Deeds {
        Deeds {
            input: Input(self.down.0 | std::mem::take(&mut self.since_last_step).0),
            mouse: std::mem::take(&mut self.mouse),
            cursor: self.cursor,
            heading: self.heading,
        }
    }
}

pub fn read_hands(
    keyboard: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    pointer: Res<Pointer>,
    mouse: Res<Mouse>,
    cursor: Res<Cursor>,
    heading: Res<Heading>,
    table: Option<Res<ShownTable>>,
    mut fingers: ResMut<Fingers>,
    mut hushed: Local<Input>,
) {
    fingers.cursor = *cursor;
    fingers.heading = *heading;
    let mut down = Input::of(&keyboard, &buttons);
    if pointer.is_taken() {
        down.0 &= !MOUSE_BITS;
    }
    // While the train rolls on the table a key only ends that, and nobody sees what else it would do. It
    // counts for nothing until it is up again, but for the feet. The others hear of none of it.
    hushed.0 &= down.0;
    if table.is_some_and(|table| table.is_leaving()) {
        hushed.0 |= down.0 & !FEET;
        fingers.down = Input::default();
        fingers.since_last_step = Input::default();
        return;
    }
    down.0 &= !hushed.0;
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
    pub use_tool: bool,
    pub next_tool: bool,
    pub mouse: Mouse,
    pub cursor: Cursor,
    /// Has done its work and has to come up before it does anything else.
    spent: Input,
    last: Input,
}

impl Controls {
    pub fn of(&self, button: Button) -> Press {
        if self.spent.has(button as usize) {
            return Press::default();
        }
        self.presses[button as usize]
    }

    /// Whether the feet want to go somewhere or something has just been pressed.
    pub fn is_anything_new(&self) -> bool {
        self.walk != Vec2::ZERO
            || self.pause
            || self.use_tool
            || self.next_tool
            || self.presses.iter().any(|press| press.just)
    }

    /// Only the feet are free.
    pub fn only_walk(&mut self) {
        self.presses = default();
        (self.use_tool, self.next_tool) = (false, false);
        (self.confirm, self.pause, self.digit) = (false, false, None);
    }

    /// Lies there and can only wait, or read the page of the pause.
    pub fn lie_still(&mut self) {
        let is_paused = self.pause;
        self.only_walk();
        (self.walk, self.pause) = (Vec2::ZERO, is_paused);
    }

    /// A click that is not on something that presses a key.
    pub fn clicks_beside_keys(&self) -> bool {
        self.mouse.clicked && !self.mouse.on_a_key
    }

    /// Consume the current press until release. A player with both hands
    /// on the core spends several buttons every step, even between clicks.
    /// An idle button must still report the start of its next press.
    pub fn spend(&mut self, button: Button) {
        if self.presses[button as usize].held {
            self.spent.0 |= 1 << button as usize;
        }
    }

    pub fn next(&self, deeds: Deeds) -> Self {
        let Deeds {
            input,
            mouse,
            cursor,
            heading,
        } = deeds;
        let went_down = |bit: usize| input.has(bit) && !self.last.has(bit);
        let [up, down, left, right] =
            [0, 1, 2, 3].map(|bit| f32::from(u8::from(input.has(WALK + bit))));
        Self {
            walk: heading.turn(Vec2::new(right - left, up - down)),
            presses: std::array::from_fn(|bit| Press {
                held: input.has(bit),
                just: went_down(bit),
            }),
            confirm: went_down(Button::Use as usize) || went_down(ENTER),
            pause: went_down(PAUSE),
            step: i32::from(went_down(WALK + 1)) - i32::from(went_down(WALK)),
            turn: i32::from(went_down(WALK + 3)) - i32::from(went_down(WALK + 2)),
            digit: DIGITS.chain([FOURTH_DIGIT]).position(went_down),
            use_tool: went_down(TOOL),
            next_tool: went_down(CHANGE_TOOL),
            mouse,
            cursor,
            spent: Input(self.spent.0 & input.0),
            last: input,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tools_keep_their_own_bits_and_respect_occupied_hands() {
        for key in [KeyCode::KeyC, KeyCode::KeyX] {
            let mut keys = ButtonInput::default();
            keys.press(key);
            let deeds = Deeds {
                input: Input::of(&keys, &default()),
                ..default()
            };
            let mut pressed = Controls::default().next(Deeds::read(deeds.write()));
            assert_eq!(pressed.digit, None);
            assert!(pressed.is_anything_new());
            assert_eq!(pressed.use_tool, key == KeyCode::KeyC);
            assert_eq!(pressed.next_tool, key == KeyCode::KeyX);
            assert!(!pressed.next(deeds).is_anything_new());
            pressed.only_walk();
            assert!(!pressed.is_anything_new());
        }
    }

    #[test]
    fn spending_an_idle_button_does_not_eat_the_next_click() {
        let mut controls = Controls::default();
        let mut mouse = ButtonInput::default();
        mouse.press(MouseButton::Left);
        let click = Deeds {
            input: Input::of(&default(), &mouse),
            ..default()
        };
        controls.spend(Button::Fire);
        let mut pressed = controls.next(click);
        assert!(pressed.of(Button::Fire).just);
        pressed.spend(Button::Fire);
        assert!(!pressed.of(Button::Fire).held);
        let held = pressed.next(click);
        assert!(!held.of(Button::Fire).held);
        let released = held.next(Deeds::default());
        assert!(released.next(click).of(Button::Fire).just);
    }

    #[test]
    fn a_tap_between_two_steps_is_not_lost() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Pointer>()
            .init_resource::<Mouse>()
            .init_resource::<Cursor>()
            .init_resource::<Heading>()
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
        assert!(pressed.of(Button::Use).just && pressed.confirm);
        let released = pressed.next(fingers.take());
        assert!(!released.of(Button::Use).held && !released.confirm);
    }
}
