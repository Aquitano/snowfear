//! What everybody sets for themselves besides the sound: how the view follows the mouse, the window, and which key
//! does what. It is kept for the next time. A key that has been changed is swapped as soon as it arrives, so
//! everything else in the game only knows the usual ones.

use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{LazyLock, RwLock},
};

use bevy::{
    ecs::message::MessageMutator,
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput, NativeKey},
        mouse::MouseButtonInput,
    },
    platform::collections::HashMap,
    prelude::*,
    window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode},
};
use serde::{Deserialize, Serialize};

use crate::{
    controls::Physical,
    menu::{Menu, MenuKind},
    sound::{By, Cue, by},
    volume,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Main,
    Sound,
    Mouse,
    Graphics,
    Controls,
}

/// Every key that somebody can change, by its usual place, and what it does.
pub const KEYS: [(KeyCode, &str); 19] = [
    (KeyCode::KeyW, "Walk ahead"),
    (KeyCode::KeyS, "Walk back"),
    (KeyCode::KeyA, "Walk left"),
    (KeyCode::KeyD, "Walk right"),
    (KeyCode::Space, "Dash or jump"),
    (KeyCode::KeyE, "Use, hold to work"),
    (KeyCode::KeyR, "Load, or turn"),
    (KeyCode::KeyQ, "Build, or move"),
    (KeyCode::Tab, "Pack"),
    (KeyCode::Digit1, "First weapon"),
    (KeyCode::Digit2, "Second weapon"),
    (KeyCode::Digit3, "Third weapon"),
    (KeyCode::KeyF, "Throw a flare"),
    (KeyCode::KeyC, "Use field tool"),
    (KeyCode::KeyX, "Swap field tool"),
    (KeyCode::KeyG, "Hold for the map"),
    (KeyCode::KeyH, "Whistle at a stop"),
    (KeyCode::KeyV, "Change view"),
    (KeyCode::KeyM, "Sound on or off"),
];

/// In percent, and in degrees from the lower to the upper edge.
const SPEEDS: [u16; 10] = [25, 50, 75, 100, 125, 150, 200, 250, 300, 400];
const LENSES: [u16; 6] = [55, 60, 68, 75, 82, 90];

/// Nothing in the game listens to it.
const NOTHING: KeyCode = KeyCode::F35;

#[derive(Resource, Clone, PartialEq, Debug)]
pub struct Settings {
    speed: u16,
    pub is_inverted: bool,
    pub has_large_cursor: bool,
    pub is_fullscreen: bool,
    pub has_vsync: bool,
    lens: u16,
    /// What is pressed for each of `KEYS`.
    keys: [Physical; KEYS.len()],
    /// What is printed on the keys here, as far as they have been pressed.
    printed: HashMap<KeyCode, String>,
    /// The next key is for this one of `KEYS`.
    pub waits_for: Option<u8>,
    /// Which other one has got another key with the last change, or why there was none.
    pub note: String,
    /// Without it nothing is kept.
    kept_in: Option<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            speed: 100,
            is_inverted: false,
            has_large_cursor: false,
            is_fullscreen: false,
            has_vsync: true,
            lens: 68,
            keys: KEYS.map(|(key, _)| Physical::Key(key)),
            printed: default(),
            waits_for: None,
            note: String::new(),
            kept_in: None,
        }
    }
}

/// The file. Whatever is missing in it stays as usual.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Kept {
    mouse_speed: Option<u16>,
    mouse_inverted: bool,
    large_cursor: bool,
    fullscreen: bool,
    vsync: Option<bool>,
    field_of_view: Option<u16>,
    keys: BTreeMap<String, String>,
    printed: BTreeMap<String, String>,
}

impl Settings {
    pub fn load() -> Self {
        // The tests leave alone what the player has.
        let mut settings = Self::open(volume::place_of("settings.json").filter(|_| !cfg!(test)));
        // A browser only fills the screen after a click.
        settings.is_fullscreen &= !cfg!(target_arch = "wasm32");
        settings
    }

    fn open(place: Option<PathBuf>) -> Self {
        let mut settings = Self::default();
        let text = place.as_ref().and_then(volume::read);
        if let Some(kept) = text.and_then(|text| serde_json::from_str::<Kept>(&text).ok()) {
            settings.take(&kept);
        }
        settings.kept_in = place;
        settings
    }

    fn take(&mut self, kept: &Kept) {
        let one_of = |all: &[u16], it: Option<u16>| it.filter(|it| all.contains(it));
        self.speed = one_of(&SPEEDS, kept.mouse_speed).unwrap_or(self.speed);
        self.lens = one_of(&LENSES, kept.field_of_view).unwrap_or(self.lens);
        (self.is_inverted, self.is_fullscreen) = (kept.mouse_inverted, kept.fullscreen);
        self.has_large_cursor = kept.large_cursor;
        self.has_vsync = kept.vsync.unwrap_or(true);
        for (code, name) in &kept.printed {
            if let Some(code) = code_of(code) {
                self.printed.insert(code, name.clone());
            }
        }
        let usual = self.keys;
        for (key, (_, title)) in self.keys.iter_mut().zip(KEYS) {
            *key = kept
                .keys
                .get(title)
                .and_then(|it| physical_of(it))
                .unwrap_or(*key);
        }
        // Somebody has written that by hand, and two of them would have the same key.
        if (1..KEYS.len()).any(|index| self.keys[..index].contains(&self.keys[index])) {
            self.keys = usual;
        }
    }

    fn save(&self) {
        let Some(place) = &self.kept_in else { return };
        let kept = Kept {
            mouse_speed: Some(self.speed),
            mouse_inverted: self.is_inverted,
            large_cursor: self.has_large_cursor,
            fullscreen: self.is_fullscreen,
            vsync: Some(self.has_vsync),
            field_of_view: Some(self.lens),
            keys: KEYS
                .iter()
                .zip(self.keys)
                .map(|((_, title), key)| {
                    let name = match key {
                        Physical::Key(code) => format!("{code:?}"),
                        Physical::Mouse(button) => format!("Mouse{button:?}"),
                    };
                    ((*title).into(), name)
                })
                .collect(),
            printed: (self.printed.iter())
                .map(|(code, name)| (format!("{code:?}"), name.clone()))
                .collect(),
        };
        if let Ok(text) = serde_json::to_string_pretty(&kept) {
            volume::write(place, &text);
        }
    }

    pub fn change(&mut self, change: impl FnOnce(&mut Self)) {
        change(self);
        self.save();
    }

    /// How fast the view turns, compared to usual.
    pub fn speed(&self) -> f32 {
        f32::from(self.speed) / 100.0
    }

    pub fn lens(&self) -> f32 {
        f32::from(self.lens).to_radians()
    }

    pub fn turn_speed(&mut self, by: i32, goes_around: bool) {
        self.change(|it| it.speed = next_of(&SPEEDS, it.speed, by, goes_around));
    }

    pub fn turn_lens(&mut self, by: i32, goes_around: bool) {
        self.change(|it| it.lens = next_of(&LENSES, it.lens, by, goes_around));
    }

    pub fn speed_name(&self) -> String {
        format!("{} %", self.speed)
    }

    pub fn lens_name(&self) -> String {
        format!("{}°", self.lens)
    }

    pub fn window(&self) -> (WindowMode, PresentMode) {
        let mode = match self.is_fullscreen {
            true => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            false => WindowMode::Windowed,
        };
        let present = match self.has_vsync {
            true => PresentMode::AutoVsync,
            false => PresentMode::AutoNoVsync,
        };
        (mode, present)
    }

    /// What is written on whatever is pressed for this one of `KEYS`.
    pub fn name_of(&self, index: u8) -> String {
        match self.keys[usize::from(index)] {
            Physical::Key(code) => self.printed(code),
            Physical::Mouse(MouseButton::Middle) => "WHEEL".into(),
            Physical::Mouse(MouseButton::Back) => "MOUSE 4".into(),
            Physical::Mouse(MouseButton::Forward) => "MOUSE 5".into(),
            Physical::Mouse(MouseButton::Other(number)) => format!("MOUSE {number}"),
            Physical::Mouse(_) => "MOUSE".into(),
        }
    }

    /// Until a key has been pressed once, that is a guess.
    fn printed(&self, code: KeyCode) -> String {
        let known = self.printed.get(&code).cloned();
        known.unwrap_or_else(|| usual_name(code))
    }

    /// Gives it this key. Whoever had that one gets the old one.
    fn assign(&mut self, index: u8, key: Physical) {
        let index = usize::from(index);
        self.note.clear();
        let old = self.keys[index];
        if let Some(rival) = (self.keys.iter()).position(|it| *it == key && *it != old) {
            self.keys[rival] = old;
            let name = self.name_of(rival as u8);
            self.note = format!("{} is on {name} now", KEYS[rival].1);
        }
        self.keys[index] = key;
        self.save();
    }

    pub fn use_the_usual_keys(&mut self) {
        self.change(|it| it.keys = Self::default().keys);
        self.note = "All keys are as usual again".into();
    }

    /// The usual key for what somebody has pressed.
    fn usual_for(&self, pressed: Physical) -> Option<KeyCode> {
        if let Some(index) = self.keys.iter().position(|it| *it == pressed) {
            return Some(KEYS[index].0);
        }
        match pressed {
            // What it usually does is on another key.
            Physical::Key(code) if KEYS.iter().any(|(it, _)| *it == code) => Some(NOTHING),
            Physical::Key(_) | Physical::Mouse(_) => None,
        }
    }
}

/// What is written on the keys of this computer. Words about keys are put together all over the game, and they are
/// only ever read here.
static NAMES: LazyLock<RwLock<HashMap<KeyCode, String>>> = LazyLock::new(default);

/// What is written on the key that does what this one usually does.
pub fn key(usual: KeyCode) -> String {
    let names = NAMES.read().unwrap_or_else(|broken| broken.into_inner());
    let name = names.get(&usual).cloned();
    name.unwrap_or_else(|| usual_name(usual))
}

/// A line with the name of a key in it, which can become another one.
#[derive(Component)]
pub struct Keyed(pub &'static str, pub KeyCode, pub &'static str);

impl Keyed {
    pub fn line(&self) -> String {
        format!("{}{}{}", self.0, key(self.1), self.2)
    }
}

pub fn name_keys(settings: Res<Settings>, mut lines: Query<(&Keyed, &mut Text)>) {
    let names = (0..)
        .zip(KEYS)
        .map(|(index, (usual, _))| (usual, settings.name_of(index)));
    *NAMES.write().unwrap_or_else(|broken| broken.into_inner()) = names.collect();
    for (keyed, mut text) in &mut lines {
        let line = keyed.line();
        if text.0 != line {
            text.0 = line;
        }
    }
}

fn next_of(all: &[u16], now: u16, by: i32, goes_around: bool) -> u16 {
    let at = all.iter().position(|it| *it == now).unwrap_or(0) as i32 + by;
    let last = all.len() as i32 - 1;
    all[match goes_around {
        true => at.rem_euclid(last + 1),
        false => at.clamp(0, last),
    } as usize]
}

/// Every key that somebody could want. Those for the size of the cursor stay what they are.
const CODES: [KeyCode; 79] = {
    use KeyCode::*;
    [
        KeyA,
        KeyB,
        KeyC,
        KeyD,
        KeyE,
        KeyF,
        KeyG,
        KeyH,
        KeyI,
        KeyJ,
        KeyK,
        KeyL,
        KeyM,
        KeyN,
        KeyO,
        KeyP,
        KeyQ,
        KeyR,
        KeyS,
        KeyT,
        KeyU,
        KeyV,
        KeyW,
        KeyX,
        KeyY,
        KeyZ,
        Digit0,
        Digit1,
        Digit2,
        Digit3,
        Digit4,
        Digit5,
        Digit6,
        Digit7,
        Digit8,
        Digit9,
        Space,
        Tab,
        Backspace,
        Delete,
        Insert,
        Home,
        End,
        PageUp,
        PageDown,
        ArrowUp,
        ArrowDown,
        ArrowLeft,
        ArrowRight,
        ShiftLeft,
        ShiftRight,
        ControlLeft,
        ControlRight,
        AltLeft,
        AltRight,
        CapsLock,
        BracketLeft,
        BracketRight,
        Semicolon,
        Quote,
        Backquote,
        Backslash,
        IntlBackslash,
        Comma,
        Period,
        Slash,
        Numpad0,
        Numpad1,
        Numpad2,
        Numpad3,
        Numpad4,
        Numpad5,
        Numpad6,
        Numpad7,
        Numpad8,
        Numpad9,
        NumpadMultiply,
        NumpadDivide,
        NumpadDecimal,
    ]
};

fn code_of(name: &str) -> Option<KeyCode> {
    CODES.into_iter().find(|code| format!("{code:?}") == name)
}

fn physical_of(name: &str) -> Option<Physical> {
    let buttons = [MouseButton::Middle, MouseButton::Back, MouseButton::Forward];
    let button = (buttons.into_iter()).find(|button| format!("Mouse{button:?}") == name);
    // Any further one has a number.
    let button = button.or_else(|| {
        let number = name.strip_prefix("MouseOther(")?.strip_suffix(')')?;
        Some(MouseButton::Other(number.parse().ok()?))
    });
    let button = button.map(Physical::Mouse);
    button.or_else(|| code_of(name).map(Physical::Key))
}

/// As on an American keyboard.
fn usual_name(code: KeyCode) -> String {
    let sign = match code {
        KeyCode::Minus => "-",
        KeyCode::Equal => "=",
        KeyCode::BracketLeft => "[",
        KeyCode::BracketRight => "]",
        KeyCode::Semicolon => ";",
        KeyCode::Quote => "'",
        KeyCode::Backquote => "`",
        KeyCode::Backslash | KeyCode::IntlBackslash => "\\",
        KeyCode::Comma => ",",
        KeyCode::Period => ".",
        KeyCode::Slash => "/",
        KeyCode::ArrowUp => "UP",
        KeyCode::ArrowDown => "DOWN",
        KeyCode::ArrowLeft => "LEFT",
        KeyCode::ArrowRight => "RIGHT",
        KeyCode::PageUp => "PAGE UP",
        KeyCode::PageDown => "PAGE DOWN",
        KeyCode::ShiftLeft | KeyCode::ShiftRight => "SHIFT",
        KeyCode::ControlLeft | KeyCode::ControlRight => "CTRL",
        KeyCode::AltLeft | KeyCode::AltRight => "ALT",
        _ => {
            let name = format!("{code:?}");
            let name = name.trim_start_matches("Key").trim_start_matches("Digit");
            return name.replace("Numpad", "NUM ").to_uppercase();
        }
    };
    sign.into()
}

/// The letter that is printed on it. Shift changes the other signs, so those keep the name of their place.
fn print_of(logical: &Key) -> Option<String> {
    let Key::Character(sign) = logical else {
        return None;
    };
    let upper = sign.to_uppercase();
    // The font has no others, and on a keyboard with those the usual names are printed as well.
    let is_known = |sign: char| {
        sign.is_ascii_alphabetic() || matches!(sign, 'À'..='ž' if sign.is_alphabetic())
    };
    let is_letter = upper.chars().count() == 1 && upper.chars().all(is_known);
    is_letter.then_some(upper)
}

/// The buttons at the side of a mouse and its wheel can be keys as well.
pub fn press_with_the_mouse(
    mut buttons: MessageReader<MouseButtonInput>,
    mut keys: MessageWriter<KeyboardInput>,
    menu: Res<Menu>,
    mut settings: ResMut<Settings>,
    mut cues: MessageWriter<By>,
) {
    for event in buttons.read() {
        let is_down = event.state == ButtonState::Pressed;
        if let Some(index) = settings.waits_for.filter(|_| is_down) {
            settings.waits_for = None;
            // These two shoot and strike, and click on the pages.
            if !matches!(event.button, MouseButton::Left | MouseButton::Right) && asks(&menu) {
                settings.assign(index, Physical::Mouse(event.button));
                cues.write(by(Cue::MenuConfirm));
            }
            continue;
        }
        if let Some(key_code) = settings.usual_for(Physical::Mouse(event.button)) {
            keys.write(KeyboardInput {
                key_code,
                logical_key: Key::Unidentified(NativeKey::Unidentified),
                state: event.state,
                text: None,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
        }
    }
}

fn asks(menu: &Menu) -> bool {
    matches!(
        menu.kind,
        Some(MenuKind::Settings {
            page: Page::Controls,
            ..
        })
    )
}

/// Learns what is printed on the keys, takes the one that somebody chooses, and turns all others into the usual ones.
pub fn swap_keys(
    mut events: MessageMutator<KeyboardInput>,
    menu: Res<Menu>,
    mut settings: ResMut<Settings>,
    mut held: ResMut<ButtonInput<KeyCode>>,
    mut cues: MessageWriter<By>,
    mut before: Local<Option<[Physical; KEYS.len()]>>,
) {
    // Whatever was down before the last change would never come up again under its new name.
    if before
        .replace(settings.keys)
        .is_some_and(|it| it != settings.keys)
    {
        held.reset_all();
    }
    if settings.waits_for.is_some() && !asks(&menu) {
        settings.waits_for = None;
    }
    for event in events.read() {
        // That one comes from the mouse and is right already.
        if event.window == Entity::PLACEHOLDER {
            continue;
        }
        let code = event.key_code;
        // A key that is held down is down already. Without this, one that has just been chosen would count as pressed.
        if event.repeat {
            drop_key(event);
            continue;
        }
        if let Some(name) = print_of(&event.logical_key)
            && settings.printed(code) != name
        {
            settings.printed.insert(code, name);
        }
        if event.state == ButtonState::Pressed
            && let Some(index) = settings.waits_for.take()
        {
            drop_key(event);
            settings.note.clear();
            if code == KeyCode::Escape {
                continue;
            }
            // In a browser Ctrl and W close the page, and nobody can stop that.
            let is_ctrl = matches!(code, KeyCode::ControlLeft | KeyCode::ControlRight);
            let is_free = CODES.contains(&code) && !(is_ctrl && cfg!(target_arch = "wasm32"));
            match is_free {
                true => settings.assign(index, Physical::Key(code)),
                false => settings.note = "That key has something else to do".into(),
            }
            cues.write(by(match is_free {
                true => Cue::MenuConfirm,
                false => Cue::MenuRefuse,
            }));
            continue;
        }
        if let Some(usual) = settings.usual_for(Physical::Key(code)) {
            // Its sign has no meaning of its own any more, like the + for the cursor.
            drop_key(event);
            event.key_code = usual;
        }
    }
}

fn drop_key(event: &mut KeyboardInput) {
    event.key_code = NOTHING;
    event.logical_key = Key::Unidentified(NativeKey::Unidentified);
}

/// F11 works everywhere. In a browser that is the browser's own.
#[cfg(not(target_arch = "wasm32"))]
pub fn fill_the_screen(keys: Res<ButtonInput<KeyCode>>, mut settings: ResMut<Settings>) {
    if keys.just_pressed(KeyCode::F11) {
        settings.change(|it| it.is_fullscreen = !it.is_fullscreen);
    }
}

pub fn fit_the_window(
    settings: Res<Settings>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
) {
    let (mode, present) = settings.window();
    if window.mode != mode {
        window.mode = mode;
    }
    if window.present_mode != present {
        window.present_mode = present;
    }
}

#[cfg(test)]
mod tests {
    use bevy::input::InputPlugin;

    use super::*;

    #[test]
    fn a_changed_key_is_swapped_and_is_still_there_the_next_time() {
        let folder = std::env::temp_dir().join(format!("snowfear-settings-{}", std::process::id()));
        let place = folder.join("settings.json");
        let mut settings = Settings::open(Some(place.clone()));
        let (dash, left) = (4, 2);
        settings.assign(dash, Physical::Key(KeyCode::KeyA));
        assert_eq!([dash, left].map(|it| settings.name_of(it)), ["A", "SPACE"]);
        assert!(settings.note.contains("Walk left"));
        settings.assign(dash, Physical::Mouse(MouseButton::Other(6)));
        settings.turn_speed(1, false);
        let again = Settings::open(Some(place.clone()));
        assert_eq!((again.keys, again.speed()), (settings.keys, 1.25));
        // What nobody can read does no harm.
        for nonsense in [
            "",
            "{",
            "[1]",
            r#"{"mouse_speed":7,"field_of_view":900}"#,
            r#"{"keys":{"Pack":"KeyW","Change view":"Escape"}}"#,
        ] {
            std::fs::write(&place, nonsense).unwrap();
            let read = Settings::open(Some(place.clone()));
            let usual = Settings {
                kept_in: read.kept_in.clone(),
                ..default()
            };
            assert_eq!(read, usual, "{nonsense}");
        }
        let _ = std::fs::remove_dir_all(folder);
    }

    struct Keyboard(App);

    impl Keyboard {
        fn new() -> Self {
            let mut app = App::new();
            app.add_plugins(InputPlugin)
                .init_resource::<Settings>()
                .init_resource::<Menu>()
                .add_message::<By>()
                .add_systems(
                    PreUpdate,
                    (press_with_the_mouse, swap_keys)
                        .chain()
                        .before(bevy::input::InputSystems),
                );
            app.world_mut().resource_mut::<Menu>().kind = Some(MenuKind::Settings {
                page: Page::Controls,
                in_round: false,
            });
            Self(app)
        }

        fn key(&mut self, key_code: KeyCode, sign: &str, state: ButtonState) {
            self.sends(key_code, sign, state, false);
        }

        fn sends(&mut self, key_code: KeyCode, sign: &str, state: ButtonState, repeat: bool) {
            let window = self.0.world_mut().spawn_empty().id();
            self.0.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Character(sign.into()),
                state,
                text: None,
                repeat,
                window,
            });
            self.0.update();
        }

        fn button(&mut self, button: MouseButton, state: ButtonState) {
            let window = self.0.world_mut().spawn_empty().id();
            self.0.world_mut().write_message(MouseButtonInput {
                button,
                state,
                window,
            });
            self.0.update();
        }

        fn asks_for(&mut self, index: u8) {
            self.0.world_mut().resource_mut::<Settings>().waits_for = Some(index);
        }

        fn down(&self) -> Vec<KeyCode> {
            let keys = self.0.world().resource::<ButtonInput<KeyCode>>();
            let mut down: Vec<_> = keys.get_pressed().copied().collect();
            down.retain(|key| *key != NOTHING);
            down
        }
    }

    #[test]
    fn everything_else_only_hears_the_usual_key() {
        use ButtonState::{Pressed, Released};
        let mut keyboard = Keyboard::new();
        // Use goes to T, and E does nothing any more.
        keyboard.asks_for(5);
        keyboard.key(KeyCode::KeyT, "t", Pressed);
        assert_eq!(keyboard.down(), []);
        keyboard.sends(KeyCode::KeyT, "t", Pressed, true);
        assert_eq!(keyboard.down(), []);
        keyboard.key(KeyCode::KeyT, "t", Released);
        keyboard.key(KeyCode::KeyT, "t", Pressed);
        assert_eq!(keyboard.down(), [KeyCode::KeyE]);
        keyboard.key(KeyCode::KeyT, "t", Released);
        keyboard.key(KeyCode::KeyE, "e", Pressed);
        assert_eq!(keyboard.down(), []);
        keyboard.key(KeyCode::KeyE, "e", Released);
        // The pack goes to a button of the mouse.
        keyboard.asks_for(8);
        keyboard.button(MouseButton::Back, Pressed);
        keyboard.button(MouseButton::Back, Released);
        assert_eq!(keyboard.down(), []);
        keyboard.button(MouseButton::Back, Pressed);
        assert_eq!(keyboard.down(), [KeyCode::Tab]);
        keyboard.button(MouseButton::Back, Released);
        assert_eq!(keyboard.down(), []);
        // Somebody walks while they give that to another key. It still ends when they let go.
        keyboard.key(KeyCode::KeyW, "w", Pressed);
        assert_eq!(keyboard.down(), [KeyCode::KeyW]);
        keyboard.asks_for(0);
        for (key_code, sign) in [(KeyCode::KeyW, "w"), (KeyCode::KeyI, "i")] {
            let window = keyboard.0.world_mut().spawn_empty().id();
            keyboard.0.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Character(sign.into()),
                state: Pressed,
                text: None,
                repeat: sign == "w",
                window,
            });
        }
        keyboard.0.update();
        keyboard.key(KeyCode::KeyW, "w", Released);
        assert_eq!(keyboard.down(), []);
        keyboard.key(KeyCode::KeyI, "i", Released);
        // Nobody can give away the way out, and on a German keyboard this one is called Z.
        keyboard.asks_for(5);
        keyboard.key(KeyCode::Enter, "\r", Pressed);
        keyboard.asks_for(5);
        keyboard.key(KeyCode::KeyY, "z", Pressed);
        // A Russian one has two letters on each key, and the font only one of them.
        keyboard.key(KeyCode::KeyG, "п", Pressed);
        let settings = keyboard.0.world().resource::<Settings>();
        assert_eq!(
            [5, 8, 15].map(|it| settings.name_of(it)),
            ["Z", "MOUSE 4", "G"]
        );
    }
}
