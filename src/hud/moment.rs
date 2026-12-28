//! The large words at the end of a boss and of a round. They come slowly over the picture and go by
//! themselves, and no key waits for them.

use bevy::prelude::*;

use super::{
    ACCENT, Font, SHADOW, TEXT, column, enamel::Plate, ending_title, full_screen, lettering,
    padded, put, show,
};
use crate::{
    effects::Banner,
    journey::SEES_THE_END,
    own::Own,
    run::{Ending, Run, Screen},
    sound::{By, Cue},
};

/// Seconds until they come, since the last blow has to be seen first, and in which they come and go.
const WAITS: f32 = 0.3;
const COMES_IN: f32 = 0.9;
const GOES_IN: f32 = 0.5;
/// Seconds of all that together.
pub const SLAIN_LASTS: f32 = 3.8;
const END_LASTS: f32 = 3.5;
/// How much larger the letters are at first.
const LARGER: f32 = 0.16;
/// Times the usual height of a letter. The longest name still fits a narrow window.
const SLAIN_HIGH: f32 = 3.0;
const END_HIGH: f32 = 6.0;
/// Hundredths of the height of the picture over it, so that whoever fights on sees what is around them.
const SLAIN_AT: f32 = 12.0;

const DEAD: Color = Color::srgb(0.88, 0.20, 0.16);
const BRASS: Color = Color::srgb(0.72, 0.55, 0.28);
const NIGHT: Color = Color::srgb(0.02, 0.02, 0.04);

#[derive(Resource, Default)]
pub struct Moment {
    words: Option<Words>,
    /// The end of this round has had its words.
    has_ended: bool,
}

struct Words {
    title: String,
    /// On the plate beneath it.
    under: String,
    color: Color,
    /// Of the whole round and not only of a boss.
    is_end: bool,
    age: f32,
}

impl Words {
    fn lasts(&self) -> f32 {
        if self.is_end { END_LASTS } else { SLAIN_LASTS }
    }

    /// How much of them is there, 0 to 1, fast at first.
    fn has_come(&self) -> f32 {
        let share = ((self.age - WAITS) / COMES_IN).clamp(0.0, 1.0);
        1.0 - (1.0 - share).powi(3)
    }

    fn is_left(&self) -> f32 {
        ((self.lasts() - self.age) / GOES_IN).clamp(0.0, 1.0)
    }
}

impl Moment {
    pub fn is_on(&self) -> bool {
        self.words.is_some()
    }

    /// The words are about a boss, and the round goes on.
    pub fn is_slain(&self) -> bool {
        self.words.as_ref().is_some_and(|words| !words.is_end)
    }

    #[cfg(test)]
    pub fn title(&self) -> Option<&str> {
        self.words.as_ref().map(|it| it.title.as_str())
    }

    pub fn slain(&mut self, name: &str, worth: String) {
        self.words = Some(Words {
            title: format!("{name} IS SLAIN"),
            under: worth,
            color: ACCENT,
            is_end: false,
            age: 0.0,
        });
    }
}

/// What a round ends with. Whoever has stopped it themselves reads only the page.
fn last_word(ending: Ending, is_crew: bool) -> Option<(&'static str, Color)> {
    Some(match ending {
        Ending::TookTheCore => ("VICTORY", ACCENT),
        Ending::Frozen | Ending::Killed if is_crew => ("ALL DEAD", DEAD),
        Ending::Frozen | Ending::Killed => ("YOU DIED", DEAD),
        Ending::CarriedOff | Ending::LeftBehind if is_crew => ("ALL LOST", DEAD),
        Ending::CarriedOff | Ending::LeftBehind => ("YOU ARE LOST", DEAD),
        Ending::Retired | Ending::GaveUp => return None,
    })
}

/// Seconds of the last screen until its page comes. This is the same on every computer.
pub fn page_waits(run: &Run) -> f32 {
    let word = run.ending.and_then(|ending| last_word(ending, false));
    word.map_or(0.0, |_| END_LASTS - SEES_THE_END)
}

pub fn play_moment(
    time: Res<Time<Real>>,
    run: Res<Run>,
    own: Res<Own>,
    banner: Res<Banner>,
    screen: Res<State<Screen>>,
    mut moment: ResMut<Moment>,
    mut cues: MessageWriter<By>,
) {
    let moment = &mut *moment;
    match run.ending {
        Some(ending) if !moment.has_ended => {
            moment.has_ended = true;
            let word = last_word(ending, run.players() > 1);
            moment.words = word.map(|(title, color)| Words {
                title: title.into(),
                under: ending_title(ending, &run).into(),
                color,
                is_end: true,
                age: 0.0,
            });
        }
        Some(_) => {}
        None => {
            moment.has_ended = false;
            moment.words.take_if(|words| words.is_end);
        }
    }
    let is_playing = *screen.get() == Screen::Playing;
    moment.words.take_if(|it| !it.is_end && !is_playing);
    let Some(words) = &mut moment.words else {
        return;
    };
    if words.age == 0.0 {
        let sounds: &[(Cue, f32)] = match run.ending {
            None => &[(Cue::Boom, 0.6), (Cue::Built, 0.75)],
            Some(Ending::TookTheCore) => {
                &[(Cue::Boom, 0.6), (Cue::Built, 0.75), (Cue::Whistle, 1.0)]
            }
            Some(_) => &[(Cue::PowerDies, 0.6)],
        };
        cues.write_batch(sounds.iter().map(|(cue, pitch)| By(*cue, *pitch)));
    }
    words.age += time.delta_secs();
    // A warning needs the place.
    let is_warned = banner.of(own.player.who).is_some_and(|it| it.is_bad);
    if is_warned && !words.is_end {
        words.age = words.age.max(SLAIN_LASTS - GOES_IN);
    }
    moment.words.take_if(|words| words.age >= words.lasts());
}

#[derive(Component)]
pub enum MomentPart {
    Whole,
    /// Behind the words, from one side to the other.
    Band,
    /// Runs out to both sides over and under them.
    Rule,
    /// One of each height, because letters are only sized once.
    Title {
        is_end: bool,
    },
    Plate,
    Line,
}

pub fn spawn_moment(commands: &mut Commands, font: &Font) {
    let whole = Node {
        display: Display::None,
        flex_direction: FlexDirection::Column,
        ..full_screen()
    };
    let band = Node {
        width: percent(100),
        padding: UiRect::vertical(px(4)),
        align_items: AlignItems::Center,
        ..column(4.0)
    };
    let rule = || {
        let node = Node {
            height: px(1),
            ..default()
        };
        (MomentPart::Rule, BackgroundColor(BRASS), node)
    };
    commands
        .spawn((MomentPart::Whole, BackgroundColor(Color::NONE), whole))
        .with_children(|whole| {
            whole
                .spawn((MomentPart::Band, BackgroundColor(Color::NONE), band))
                .with_children(|band| {
                    band.spawn(rule());
                    for (is_end, high) in [(false, SLAIN_HIGH), (true, END_HIGH)] {
                        let title = lettering(font, "", high, ACCENT);
                        band.spawn((MomentPart::Title { is_end }, title));
                    }
                    band.spawn((MomentPart::Plate, Plate::Note.node(), padded(6.0, 1.0)))
                        .with_child((MomentPart::Line, lettering(font, "", 1.0, TEXT)));
                    band.spawn(rule());
                });
        });
}

pub fn show_moment(
    moment: Res<Moment>,
    mut parts: Query<(
        &MomentPart,
        &mut Node,
        &mut UiTransform,
        Option<&mut BackgroundColor>,
        Option<&mut ImageNode>,
        Option<(&mut Text, &mut TextColor)>,
        Option<&mut TextShadow>,
    )>,
) {
    for (part, mut node, mut transform, ground, image, text, shadow) in &mut parts {
        if let MomentPart::Whole = part {
            show(&mut node, moment.is_on());
        }
        let Some(words) = &moment.words else {
            continue;
        };
        let has_come = words.has_come();
        let solid = has_come * words.is_left();
        let paint = |color: Color| {
            if let Some(mut ground) = ground {
                ground.set_if_neq(BackgroundColor(color));
            }
        };
        let fade = |shadow: Option<Mut<TextShadow>>| {
            if let Some(mut shadow) = shadow {
                shadow.color = SHADOW.with_alpha(SHADOW.alpha() * solid);
            }
        };
        match part {
            MomentPart::Whole => {
                let (place, above) = match words.is_end {
                    true => (JustifyContent::Center, px(0)),
                    false => (JustifyContent::FlexStart, vh(SLAIN_AT)),
                };
                if (node.justify_content, node.padding.top) != (place, above) {
                    (node.justify_content, node.padding.top) = (place, above);
                }
                // It stays dark until the page is there.
                let dark = if words.is_end { 0.6 * has_come } else { 0.0 };
                paint(NIGHT.with_alpha(dark));
            }
            MomentPart::Band => paint(NIGHT.with_alpha(0.5 * solid)),
            MomentPart::Rule => {
                // The instruments are still there after a boss.
                let far = if words.is_end { 88.0 } else { 64.0 };
                node.width = percent(far * has_come);
                paint(BRASS.with_alpha(solid));
            }
            MomentPart::Title { is_end } => {
                show(&mut node, *is_end == words.is_end);
                transform.scale = Vec2::splat(1.0 + LARGER * (1.0 - has_come));
                if let Some((mut text, mut color)) = text {
                    put(&mut text, words.title.clone());
                    color.0 = words.color.with_alpha(solid);
                }
                fade(shadow);
            }
            MomentPart::Plate => {
                if let Some(mut image) = image {
                    image.color.set_alpha(solid);
                }
            }
            MomentPart::Line => {
                if let Some((mut text, mut color)) = text {
                    put(&mut text, words.under.clone());
                    color.0 = TEXT.with_alpha(solid);
                }
                fade(shadow);
            }
        }
    }
}
