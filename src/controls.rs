//! What each player does. The rules read `Controls` and never the keyboard, so it makes no
//! difference to them at which computer somebody sits.

use bevy::prelude::*;

use crate::{gear::Gear, menu::Mouse, player::Player};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Press {
    pub held: bool,
    /// Went down in this step.
    pub just: bool,
}

/// Something a player can press.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Use,
    Hit,
    Drop,
    Gear(Gear),
    Pause,
}

impl Button {
    pub fn name(self) -> &'static str {
        match self {
            Button::Use => "E",
            Button::Hit => "SPACE",
            Button::Drop => "Q",
            Button::Gear(Gear::Flare) => "F",
            Button::Gear(Gear::FireCan) => "R",
            Button::Gear(Gear::BellLine) => "G",
            Button::Pause => "ESC",
        }
    }

    pub fn key(self) -> KeyCode {
        KEYS[self.bit()][0]
    }

    fn bit(self) -> usize {
        match self {
            Button::Use => 4,
            Button::Hit => 5,
            Button::Drop => 6,
            Button::Gear(gear) => 7 + gear as usize,
            Button::Pause => 10,
        }
    }
}

/// Each line is one bit of an `Input`. First up, down, left and right.
const KEYS: [&[KeyCode]; 18] = [
    &[KeyCode::KeyW, KeyCode::ArrowUp],
    &[KeyCode::KeyS, KeyCode::ArrowDown],
    &[KeyCode::KeyA, KeyCode::ArrowLeft],
    &[KeyCode::KeyD, KeyCode::ArrowRight],
    &[KeyCode::KeyE],
    &[KeyCode::Space],
    &[KeyCode::KeyQ],
    &[KeyCode::KeyF],
    &[KeyCode::KeyR],
    &[KeyCode::KeyG],
    &[KeyCode::Escape],
    &[KeyCode::Enter],
    &[KeyCode::Digit1],
    &[KeyCode::Digit2],
    &[KeyCode::Digit3],
    &[KeyCode::Digit4],
    &[KeyCode::Digit5],
    &[KeyCode::Digit6],
];
const ENTER: usize = 11;
const DIGITS: std::ops::Range<usize> = 12..18;
/// The mouse, after the keys: a click, whether it was beside the page, and the row under it.
const CLICK: usize = 18;
const BESIDE: usize = 19;
const ROW: usize = 20;

/// Everything somebody holds down during one step, small enough to send to the other computer.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Input(pub u32);

impl Input {
    pub fn of(keyboard: &ButtonInput<KeyCode>) -> Self {
        let bits = KEYS.iter().enumerate().map(|(bit, keys)| {
            // A tap can be over within one frame.
            let is_down = keyboard.any_pressed(keys.iter().copied())
                || keyboard.any_just_pressed(keys.iter().copied());
            u32::from(is_down) << bit
        });
        Self(bits.sum())
    }

    fn with_mouse(self, mouse: &Mouse) -> Self {
        let row = mouse.row.map_or(0, |row| row as u32 + 1);
        Self(
            self.0
                | u32::from(mouse.clicked) << CLICK
                | u32::from(mouse.beside) << BESIDE
                | row << ROW,
        )
    }

    fn has(self, bit: usize) -> bool {
        self.0 >> bit & 1 == 1
    }
}

/// What the player at this computer has pressed since the last step. Several frames can pass until
/// the next one, or none.
#[derive(Resource, Default)]
pub struct Fingers {
    down: Input,
    since_last_step: Input,
}

impl Fingers {
    pub fn take(&mut self) -> Input {
        Input(self.down.0 | std::mem::take(&mut self.since_last_step).0)
    }
}

pub fn read_keyboard(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<Mouse>,
    mut fingers: ResMut<Fingers>,
) {
    fingers.down = Input::of(&keyboard);
    fingers.since_last_step.0 |= fingers.down.with_mouse(&mouse).0;
}

#[derive(Component, Clone, Default, Debug)]
pub struct Controls {
    /// Direction on the screen, x right and y up.
    pub walk: Vec2,
    pub grab: Press,
    pub hit: Press,
    pub drop: Press,
    /// One for each kind of gear, in the order of `Gear::ALL`.
    pub gear: [Press; 3],
    pub confirm: bool,
    /// Opens the pause page, or closes whatever is open.
    pub pause: bool,
    /// Moves the menu cursor, 1 is right and down.
    pub step: IVec2,
    pub digit: Option<usize>,
    pub mouse: Mouse,
    last: Input,
}

impl Controls {
    pub fn next(&self, input: Input) -> Self {
        let went_down = |bit: usize| input.has(bit) && !self.last.has(bit);
        let press = |button: Button| Press {
            held: input.has(button.bit()),
            just: went_down(button.bit()),
        };
        let [up, down, left, right] = [0, 1, 2, 3].map(|bit| i32::from(input.has(bit)));
        let [step_up, step_down, step_left, step_right] =
            [0, 1, 2, 3].map(|bit| i32::from(went_down(bit)));
        Self {
            walk: IVec2::new(right - left, up - down).as_vec2(),
            grab: press(Button::Use),
            hit: press(Button::Hit),
            drop: press(Button::Drop),
            gear: Gear::ALL.map(|gear| press(Button::Gear(gear))),
            confirm: went_down(Button::Use.bit()) || went_down(ENTER),
            pause: went_down(Button::Pause.bit()),
            step: IVec2::new(step_right - step_left, step_down - step_up),
            digit: DIGITS.into_iter().position(went_down),
            mouse: Mouse {
                row: (input.0 >> ROW).checked_sub(1).map(|row| row as usize),
                clicked: input.has(CLICK),
                beside: input.has(BESIDE),
            },
            last: input,
        }
    }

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
}

/// What both players do in this step, also while there is nobody to move.
#[derive(Resource, Default)]
pub struct Hands(pub [Controls; 2]);

pub fn hand_out(hands: Res<Hands>, mut players: Query<(&Player, &mut Controls)>) {
    for (player, mut controls) in &mut players {
        *controls = hands.0[player.who].clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tap_between_two_steps_is_not_lost() {
        let mut keyboard = ButtonInput::default();
        let mut fingers = Fingers::default();
        keyboard.press(KeyCode::KeyE);
        fingers.since_last_step.0 |= Input::of(&keyboard).0;
        keyboard.release(KeyCode::KeyE);
        keyboard.clear();
        fingers.down = Input::of(&keyboard);
        let pressed = Controls::default().next(fingers.take());
        assert!(pressed.grab.just && pressed.confirm);
        let released = pressed.next(fingers.take());
        assert!(!released.grab.held && !released.confirm);
    }

    #[test]
    fn the_mouse_goes_with_the_keys() {
        let mouse = Mouse {
            row: Some(5),
            clicked: true,
            beside: false,
        };
        let controls = Controls::default().next(Input::default().with_mouse(&mouse));
        assert_eq!(controls.mouse.row, Some(5));
        assert!(controls.mouse.clicked && !controls.mouse.beside);
        assert_eq!(Controls::default().next(Input::default()).mouse.row, None);
    }

    #[test]
    fn every_button_has_its_own_key() {
        let buttons = [Button::Use, Button::Hit, Button::Drop, Button::Pause];
        let gear = Gear::ALL.map(Button::Gear);
        let keys: Vec<KeyCode> = buttons.into_iter().chain(gear).map(Button::key).collect();
        for (index, key) in keys.iter().enumerate() {
            assert!(!keys[..index].contains(key));
        }
    }
}
