//! What each player does. The rules read `Controls` and never the keyboard, so it makes no
//! difference to them at which computer somebody sits.

use bevy::prelude::*;

use crate::{gear::Gear, menu::Mouse, party::Party, player::Player};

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
    /// Opens the page of things to build, or takes up what stands in front of the player.
    Build,
    /// Shares its key with the fire can, which is of no use aboard.
    Turn,
}

impl Button {
    pub fn name(self) -> &'static str {
        match self {
            Button::Use => "E",
            Button::Hit => "SPACE",
            Button::Drop => "Q",
            Button::Gear(Gear::Flare) => "F",
            Button::Gear(Gear::FireCan) | Button::Turn => "R",
            Button::Build => "B",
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
            Button::Turn => 8,
            Button::Build => 9,
        }
    }
}

/// Each line is one bit of an `Input`. First up, down, left and right.
const KEYS: [&[KeyCode]; 17] = [
    &[KeyCode::KeyW, KeyCode::ArrowUp],
    &[KeyCode::KeyS, KeyCode::ArrowDown],
    &[KeyCode::KeyA, KeyCode::ArrowLeft],
    &[KeyCode::KeyD, KeyCode::ArrowRight],
    &[KeyCode::KeyE],
    &[KeyCode::Space],
    &[KeyCode::KeyQ],
    &[KeyCode::KeyF],
    &[KeyCode::KeyR],
    &[KeyCode::KeyB],
    &[KeyCode::Escape],
    &[KeyCode::Enter],
    &[KeyCode::Digit1],
    &[KeyCode::Digit2],
    &[KeyCode::Digit3],
    &[KeyCode::Digit4],
    &[KeyCode::Digit5],
];
const PAUSE: usize = 10;
const ENTER: usize = 11;
const DIGITS: std::ops::Range<usize> = 12..17;
/// The mouse, after the keys: a click, whether it was beside the page, and the row under it.
const CLICK: usize = 17;
const BESIDE: usize = 18;
const ROW: usize = 19;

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
    mouse: Mouse,
}

impl Fingers {
    pub fn take(&mut self) -> Input {
        Input(self.down.0 | std::mem::take(&mut self.since_last_step).0)
            .with_mouse(&std::mem::take(&mut self.mouse))
    }
}

pub fn read_keyboard(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<Mouse>,
    mut fingers: ResMut<Fingers>,
) {
    fingers.down = Input::of(&keyboard);
    fingers.since_last_step.0 |= fingers.down.0;
    // A click belongs to the place where it happened, wherever the mouse goes after it.
    if !fingers.mouse.clicked && (mouse.clicked || mouse.row.is_some()) {
        fingers.mouse = mouse.clone();
    }
}

#[derive(Component, Clone, Default, Debug)]
pub struct Controls {
    /// Direction on the screen, x right and y up.
    pub walk: Vec2,
    pub grab: Press,
    pub hit: Press,
    pub drop: Press,
    /// One for each kind of gear, in the order of `Gear::ALL`.
    pub gear: [Press; 2],
    pub build: Press,
    pub turn: Press,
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
            build: press(Button::Build),
            turn: press(Button::Turn),
            confirm: went_down(Button::Use.bit()) || went_down(ENTER),
            pause: went_down(PAUSE),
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
}

/// What both players do in this step, also while there is nobody to move.
#[derive(Resource, Default)]
pub struct Hands(pub [Controls; 2]);

/// When one of two players turns the page for both, the other one may be about to press the same key.
/// For this many steps it does not count, or it would choose something they have not seen yet.
const TIME_TO_LOOK: u32 = 30;

/// Steps until the key that confirms counts again for two.
#[derive(Resource, Default)]
pub struct NewPage(u32);

impl NewPage {
    pub fn show(&mut self) {
        self.0 = TIME_TO_LOOK;
    }
}

pub fn look_first(party: Res<Party>, mut page: ResMut<NewPage>, mut hands: ResMut<Hands>) {
    if party.players() == 1 || page.0 == 0 {
        return;
    }
    page.0 -= 1;
    for hand in &mut hands.0 {
        hand.confirm = false;
    }
}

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
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Mouse>()
            .init_resource::<Fingers>()
            .add_systems(Update, read_keyboard);
        let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keyboard.press(KeyCode::KeyE);
        app.update();
        let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keyboard.release(KeyCode::KeyE);
        keyboard.clear();
        app.update();
        let mut fingers = app.world_mut().resource_mut::<Fingers>();
        let pressed = Controls::default().next(fingers.take());
        assert!(pressed.grab.just && pressed.confirm);
        let released = pressed.next(fingers.take());
        assert!(!released.grab.held && !released.confirm);
    }

    #[test]
    fn a_click_counts_where_it_was() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Fingers>()
            .add_systems(Update, read_keyboard);
        for first in [(Some(0), false), (None, true)] {
            app.insert_resource(Mouse {
                row: first.0,
                clicked: false,
                beside: first.1,
            });
            app.update();
            app.insert_resource(Mouse {
                row: Some(1),
                clicked: true,
                beside: false,
            });
            app.update();
            let input = app.world_mut().resource_mut::<Fingers>().take();
            let mouse = Controls::default().next(input).mouse;
            assert_eq!(
                (mouse.row, mouse.clicked, mouse.beside),
                (Some(1), true, false)
            );
        }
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
        let buttons = [Button::Use, Button::Hit, Button::Drop, Button::Build];
        let gear = Gear::ALL.map(Button::Gear);
        let keys: Vec<KeyCode> = buttons.into_iter().chain(gear).map(Button::key).collect();
        for (index, key) in keys.iter().enumerate() {
            assert!(!keys[..index].contains(key));
        }
    }
}
