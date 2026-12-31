//! What comes in from the snow on somebody's back. Whoever carries it does not see it: they do not get
//! warm beside a good fire, they hear a second breath, and it is seen in the air behind them. A friend
//! sees it all the time and can strike it off. Alone one turns one's back to the fire.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    arms::{SWING_SECONDS, swing_reaches},
    art::{
        Art, Look,
        creatures::{Act, Creature, Creatures},
        figures::Figures,
    },
    body::Stance,
    cold::Warms,
    effects::{Cloud, Effects, Particle, Say, speck, spray},
    eyes::Eyes,
    ground::Ground,
    iso::{Layer, Nudge, Pos, visible_if},
    loot::{Chance, drop_embers},
    own::Own,
    player::Player,
    run::Run,
    sound::{By, Cue, by},
    stops::AtStop,
    strangers::{BLACK_BLOOD, Breed, new_stranger, spawn_stranger},
    traces::breathe_out,
    turns::Away,
};

/// Warmth it takes each second, and the share of it that it leaves alone.
const TAKES: f32 = 1.3;
const LEAVES: f32 = 15.0;
/// Seconds outside after which one may be waiting beside the door, how often it is, and the trips
/// between two of them.
const WAITS_FOR: f32 = 15.0;
const LUCK: f32 = 0.4;
const RESTS_FOR: u32 = 4;
const BREATHES_EVERY: f32 = 5.5;
/// How near the stove burns it, in tiles, and for how long it has to.
const BY_THE_STOVE: f32 = 2.1;
const BURNS_IN: f32 = 2.4;
/// Alone one sees it now and then, for so long.
const SHOWS_EVERY: f32 = 7.0;
const SHOWS_FOR: f32 = 0.28;
const EMBERS: usize = 3;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rider {
    /// Seconds for which it has been there.
    since: f32,
    /// How much of it the fire has got, 0 to 1.
    burnt: f32,
    has_been_felt: bool,
    has_faced_the_fire: bool,
}

/// What somebody with it wins or loses each second.
pub fn chills(per_second: f32, share: f32) -> f32 {
    let takes = if share > LEAVES { TAKES } else { 0.0 };
    per_second.min(0.0) - takes
}

impl Run {
    pub fn is_anybody_ridden(&self) -> bool {
        self.people().any(|person| person.rider.is_some())
    }

    fn can_be_ridden(&self) -> bool {
        let has_rested = self
            .ridden_on
            .is_none_or(|trip| self.trips >= trip + RESTS_FOR);
        self.trips > 3 && !self.is_anybody_ridden() && has_rested
    }

    /// It gets on the back of whoever is on turn.
    pub fn saddle(&mut self) {
        self.ridden_on = Some(self.trips);
        self.me.rider = Some(Rider::default());
    }
}

/// It lies on the floor behind them, and is angry.
fn fall_off(
    commands: &mut Commands,
    art: &Art,
    ground: &Ground,
    run: &mut Run,
    chance: &mut Chance,
    (player, pos, layer): (&Player, Pos, Layer),
    is_burnt: bool,
    by: Option<usize>,
) {
    run.me.rider = None;
    let tile = ground.slide(pos.tile, -player.facing * 0.9, player.aboard);
    let mut other = new_stranger(Breed::Crawler, player.aboard);
    if !player.aboard {
        other = other.hunt_at_once();
    }
    if is_burnt {
        other.burns = 2.5;
    }
    let mut other = spawn_stranger(commands, art, tile, pos.height, other);
    if !player.aboard && run.is_docked() {
        other.insert(AtStop);
    }
    spray(commands, art, pos, layer, BLACK_BLOOD, 16);
    let side = ground.side(player.aboard);
    drop_embers(commands, art, chance, EMBERS, tile, side, by);
}

/// For whoever is on turn.
pub fn ride(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut chance: ResMut<Chance>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&Player, &Pos, &Layer)>,
    fires: Query<(&Pos, &Warms)>,
    mut was_out_for: Local<f32>,
) {
    let dt = time.delta_secs().min(0.05);
    let (player, pos, layer) = *player;
    if dt == 0.0 {
        return;
    }
    if !player.aboard {
        *was_out_for += dt;
    } else if std::mem::take(&mut *was_out_for) > WAITS_FOR
        && run.is_docked()
        && run.can_be_ridden()
        && run.rng.f32() < LUCK
    {
        run.saddle();
    }
    let Some(mut rider) = run.me.rider else {
        return;
    };
    if run.me.fallen.is_some() {
        let who = (player, *pos, *layer);
        fall_off(
            &mut commands,
            &art,
            &ground,
            &mut run,
            &mut chance,
            who,
            false,
            None,
        );
        return;
    }
    let before = rider.since;
    rider.since += dt;
    let is_due = |every: f32| (before / every).floor() < (rider.since / every).floor();
    if is_due(BREATHES_EVERY) {
        cues.write(by(Cue::RiderBreathes));
        breathe_out(&mut commands, &art, *pos, -player.facing, *layer);
    }

    let stove = run.stove();
    let by_the_stove = player.aboard && run.is_burning();
    let mut near: Vec<Vec2> = fires
        .iter()
        .filter(|(at, warms)| !player.aboard && at.tile.distance(pos.tile) < warms.reach)
        .map(|(at, _)| at.tile - pos.tile)
        .collect();
    if by_the_stove && stove.tile.distance(pos.tile) < BY_THE_STOVE {
        near.push(stove.tile - pos.tile);
    }
    let turned = |way: &Vec2| way.normalize_or_zero().dot(player.facing);
    let is_burning = near.iter().any(|way| turned(way) < -0.45);
    if by_the_stove && !rider.has_been_felt && rider.since > 9.0 {
        rider.has_been_felt = true;
        say.write(Say::new("The fire is good. You do not get warm."));
    }
    let faces = near.iter().any(|way| turned(way) > 0.45);
    if faces && !rider.has_faced_the_fire && rider.since > 12.0 {
        rider.has_faced_the_fire = true;
        say.write(Say::new("Your face is warm. Your back is ice."));
    }
    if !is_burning {
        rider.burnt = (rider.burnt - dt).max(0.0);
        run.me.rider = Some(rider);
        return;
    }
    if rider.burnt == 0.0 {
        cues.write(by(Cue::RiderBurns));
        effects.jolt(2.0);
    }
    rider.burnt += dt / BURNS_IN;
    if is_due(0.07) {
        let index = rider.since * 14.0;
        let aside = Vec2::from_angle(index * 2.4) * 0.2;
        let smoke = Cloud {
            seconds: 0.8,
            from: Vec2::splat(2.0),
            to: Vec2::new(8.0, 7.0),
            alpha: 0.7,
        };
        let at = Pos::at(pos.tile - player.facing * 0.25 + aside, pos.height + 20.0);
        let rises = Particle {
            drift: aside,
            rise: 34.0,
            gravity: 10.0,
            left: 0.8,
        };
        let grey = Color::srgb(0.5, 0.52, 0.55);
        commands.spawn((speck(&art, grey, 2.0), rises, smoke, at, *layer, Nudge(1.4)));
    }
    if rider.burnt < 1.0 {
        run.me.rider = Some(rider);
        return;
    }
    let who = (player, *pos, *layer);
    fall_off(
        &mut commands,
        &art,
        &ground,
        &mut run,
        &mut chance,
        who,
        true,
        Some(player.who),
    );
    effects.jolt(7.0);
    cues.write(by(Cue::RiderFalls));
    say.write(Say::new("It lets go of your shoulders."));
}

/// Whoever swings beside a friend strikes what sits on them. Comes right after the swing.
pub fn strike_off(
    mut commands: Commands,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut chance: ResMut<Chance>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&Player, &Pos)>,
    others: Query<(&Player, &Pos, &Layer), With<Away>>,
) {
    let (helper, from) = *player;
    if helper.swing != SWING_SECONDS {
        return;
    }
    let carries = |who: usize| run.person(who).is_some_and(|it| it.rider.is_some());
    let away = |at: &Pos| at.tile.distance(from.tile);
    let nearest = others
        .iter()
        .filter(|(friend, at, _)| {
            carries(friend.who)
                && helper.aboard == friend.aboard
                && swing_reaches(from.tile, helper.facing, at.tile)
                && ground.is_clear(from.tile, at.tile)
        })
        .min_by(|(a, at_a, _), (b, at_b, _)| {
            away(at_a).total_cmp(&away(at_b)).then(a.who.cmp(&b.who))
        });
    let Some((friend, at, layer)) = nearest else {
        return;
    };
    run.turn_to(friend.who);
    let name = run.name(friend.who);
    let who = (friend, *at, *layer);
    fall_off(
        &mut commands,
        &art,
        &ground,
        &mut run,
        &mut chance,
        who,
        false,
        Some(helper.who),
    );
    run.turn_to(helper.who);
    effects.jolt(4.0);
    cues.write(by(Cue::Hit));
    cues.write(by(Cue::RiderFalls));
    say.write(Say::new(format!("It lets go of the {name}.")));
}

/// Hangs on the back of this player.
#[derive(Component)]
pub struct OnBack(pub usize);

/// Only a picture, and not the same one on both computers.
pub fn show(
    mut commands: Commands,
    (art, creatures, figures): (Res<Art>, Res<Creatures>, Res<Figures>),
    run: Res<Run>,
    own: Res<Own>,
    eyes: Res<Eyes>,
    players: Query<(&Player, &Stance, &Pos, &Layer), Without<OnBack>>,
    mut backs: Query<(
        Entity,
        &OnBack,
        &mut Pos,
        &mut Layer,
        &mut Sprite,
        &mut Anchor,
        &mut Visibility,
    )>,
) {
    for (player, stance, at, on) in &players {
        let back = backs.iter_mut().find(|back| back.1.0 == player.who);
        let Some(rider) = run.person(player.who).and_then(|it| it.rider) else {
            if let Some((entity, ..)) = back {
                commands.entity(entity).despawn();
            }
            continue;
        };
        let look = Look::Creature {
            who: Creature::Crawler,
            frame: creatures.frame(Creature::Crawler, Act::Cling, rider.since, 0.0),
            direction: stance.facing,
        };
        let Some((_, _, mut pos, mut layer, mut sprite, mut anchor, mut visibility)) = back else {
            commands.spawn((
                crate::InRun,
                OnBack(player.who),
                *at,
                *on,
                // Its picture is cut where they are in front of it, so it lies over all that they are and hold.
                Nudge(0.7),
                Visibility::Hidden,
                art.sprite(look),
            ));
            continue;
        };
        let is_own = player.who == own.player.who;
        let shows_itself =
            run.players() == 1 && rider.since > 3.0 && rider.since % SHOWS_EVERY < SHOWS_FOR;
        // Nobody sees their own back through their own eyes.
        let is_seen = !is_own || *eyes == Eyes::Above && (shows_itself || rider.burnt > 0.0);
        visibility.set_if_neq(visible_if(is_seen));
        *pos = *at;
        layer.set_if_neq(*on);
        let hot = Color::srgb(2.2, 1.0, 0.5);
        let color = Color::WHITE.mix(&hot, rider.burnt.min(1.0));
        art.repaint(look, color, &mut sprite, &mut anchor);
        // It goes up and down with the upper body that it holds on to.
        let moves = figures.moves(stance.legs, stance.way);
        let stands_at = art.sprite(look).1;
        anchor.set_if_neq(Anchor(stands_at.0 - moves / art.size(look)));
    }
}
