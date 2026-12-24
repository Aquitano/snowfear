//! What the player does. The rules read `Controls` and never the keyboard or the mouse.

use bevy::prelude::*;

use crate::{hud::pointer::Pointer, menu::Mouse};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Press {
    pub held: bool,
    /// Went down in this step.
    pub just: bool,
}

/// Something the player can press.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    /// Uses the weapon in the hand, and nothing else.
    Fire,
    /// Strikes with the bar.
    Hit,
    /// Everything the hands do.
    Use,
    Dash,
    /// Loads the gun. Turns what is about to be put down.
    Reload,
    Build,
    Pack,
}

impl Button {
    pub fn name(self) -> &'static str {
        match self {
            Button::Fire => "LEFT",
            Button::Hit => "RIGHT",
            Button::Use => "E",
            Button::Dash => "SPACE",
            Button::Reload => "R",
            Button::Build => "B",
            Button::Pack => "TAB",
        }
    }

    pub fn key(self) -> Option<KeyCode> {
        KEYS.get(self as usize)
            .and_then(|keys| keys.first())
            .copied()
    }
}

/// Each line is one bit of an `Input`, in the order of `Button`. The mouse has the first two.
const KEYS: [&[KeyCode]; 19] = [
    &[],
    &[],
    &[KeyCode::KeyE],
    &[KeyCode::Space],
    &[KeyCode::KeyR],
    &[KeyCode::KeyB],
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
    &[KeyCode::Digit4],
    &[KeyCode::Digit5],
    &[KeyCode::Digit6],
];
const BUTTONS: usize = 7;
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
        let mouse = [MouseButton::Left, MouseButton::Right]
            .into_iter()
            .enumerate()
            .map(|(bit, button)| {
                let is_down = buttons.pressed(button) || buttons.just_pressed(button);
                u32::from(is_down) << bit
            });
        Self(keys.chain(mouse).fold(0, |all, bit| all | bit))
    }

    fn has(self, bit: usize) -> bool {
        self.0 >> bit & 1 == 1
    }
}

/// What the player has pressed since the last step. Several frames can pass until the next one, or
/// none.
#[derive(Resource, Default)]
pub struct Fingers {
    down: Input,
    since_last_step: Input,
    mouse: Mouse,
}

impl Fingers {
    pub fn take(&mut self) -> (Input, Mouse) {
        let input = Input(self.down.0 | std::mem::take(&mut self.since_last_step).0);
        (input, std::mem::take(&mut self.mouse))
    }
}

pub fn read_hands(
    keyboard: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    pointer: Res<Pointer>,
    mouse: Res<Mouse>,
    mut fingers: ResMut<Fingers>,
) {
    let mut down = Input::of(&keyboard, &buttons);
    if pointer.is_taken() {
        down.0 &= !0b11;
    }
    fingers.down = down;
    fingers.since_last_step.0 |= down.0;
    let scroll = fingers.mouse.scroll + mouse.scroll;
    // A click belongs to the place where it happened, wherever the mouse goes after it.
    if !fingers.mouse.clicked && (mouse.clicked || mouse.row.is_some()) {
        fingers.mouse = mouse.clone();
    }
    fingers.mouse.scroll = scroll;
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
    last: Input,
}

impl Controls {
    pub fn of(&self, button: Button) -> Press {
        self.presses[button as usize]
    }

    pub fn next(&self, (input, mouse): (Input, Mouse)) -> Self {
        let went_down = |bit: usize| input.has(bit) && !self.last.has(bit);
        let [up, down, left, right] =
            [0, 1, 2, 3].map(|bit| f32::from(u8::from(input.has(WALK + bit))));
        Self {
            walk: Vec2::new(right - left, up - down),
            presses: std::array::from_fn(|bit| Press {
                held: input.has(bit),
                just: went_down(bit),
            }),
            confirm: went_down(Button::Use as usize) || went_down(ENTER),
            pause: went_down(PAUSE),
            step: i32::from(went_down(WALK + 1)) - i32::from(went_down(WALK)),
            turn: i32::from(went_down(WALK + 3)) - i32::from(went_down(WALK + 2)),
            digit: DIGITS.into_iter().position(went_down),
            mouse,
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
