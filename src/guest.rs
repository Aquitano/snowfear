//! The one person who may come along on a run, and how she spends her time aboard.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Art, Look, models::FLOOR},
    controls::{Button, Controls},
    effects::Say,
    ground::Ground,
    interact::{Action, Target},
    iso::{Layer, Pos},
    journey::Blackout,
    menu::Menus,
    player::{Dropped, Player, direction_index},
    run::{Destination, Journey, Loot, Run},
    sound::{By, Cue},
    stops::{AtStop, Stop},
    strangers::Stranger,
    traces::{Treads, breath_shows, breathe_out},
    train::{BELONGINGS, BelongingId},
};

const NAME: &str = "Hanne";

const MEETING: [&str; 3] = [
    "My name is Voss. I used to walk this line and check the bolts. I left home nine days ago.",
    "I am trying to get to my sister in Lauben. It is past the Gap, if it is still there.",
    "I burned my left hand on a kettle. It looks worse than it is. I can shovel with the right.",
];
const TAKEN: &str = "Thank you. I do not need much room.";
const WARM: &str = "It is warm in here. I had forgotten I own ears.";
const CARRIED: &str = "You are heavier than you look. I had to leave your bag.";
/// What she did in the dark, one for each tunnel.
const WORK: [&str; 5] = [
    "I get up after a tunnel and feel the wall. If it is wet, the roof is going. It is dry.",
    "I swept the ash out while it was dark. It gives the good hand something to do.",
    "Ten days now. I slept for an hour, and for once I took my boots off.",
    "The burn is closing. By Lauben I shall have two hands again.",
    "I wound my watch in there. That is how I know I was not asleep.",
];
const NO_COURSE: &str =
    "You choose. I have been to every place on this line, and I was cold in all of them.";
const AT_A_STOP: &str = "I want some air, and to see who is out there. Mostly it is nobody.";
const GOODBYE: &str = "Go on. Do not let the stove go out on my account.";
pub const AT_THE_END: &str = "Hanne Voss asks if she may stay until it is light.";

fn about(to: Destination) -> &'static str {
    match to {
        Destination::Stop(Stop::Halt) => {
            "Halt 14. They let me paint the sign there once. Only once."
        }
        Destination::Stop(Stop::Post) => {
            "The weather post. They used to ring every morning to tell us it was cold."
        }
        Destination::Stop(Stop::ColdStore) => {
            "The cold store. In summer we used to find reasons to go in there."
        }
        Destination::Gap => "My sister will say I am late. She says it when I am early.",
    }
}

/// Between the stove and the route table.
const SEAT: Vec2 = Vec2::new(2.5, 0.6);
const BESIDE_SEAT: Vec2 = Vec2::new(2.5, 1.15);
const BY_THE_DOOR: Vec2 = Vec2::new(2.6, 7.9);
const DOORSTEP: Vec2 = Vec2::new(3.4, 7.0);
const OUTSIDE_DOOR: Vec2 = Vec2::new(5.2, 6.4);
const ON_THE_PLATFORM: Vec2 = Vec2::new(5.3, 5.7);

/// On the platform near a lamp, where nothing stands between her and the viewer.
fn waiting_place(stop: Stop) -> Vec2 {
    match stop {
        Stop::Halt => Vec2::new(5.7, 8.6),
        Stop::Post => Vec2::new(5.6, 4.4),
        Stop::ColdStore => Vec2::new(5.4, 11.7),
    }
}

/// Where she stands after a tunnel if something is wrong with her, and which belonging has moved to
/// which of its spots, right beside her.
struct Stand {
    tile: Vec2,
    faces: Vec2,
    beside: (BelongingId, usize),
}

const CHAIR: BelongingId = 0;
const CRATE: BelongingId = 1;
const BOOTS: BelongingId = 2;

const STANDS: [Stand; 4] = [
    Stand {
        tile: Vec2::new(1.5, 3.4),
        faces: Vec2::NEG_X,
        beside: (BOOTS, 1),
    },
    Stand {
        tile: Vec2::new(1.5, 6.3),
        faces: Vec2::NEG_X,
        beside: (CHAIR, 0),
    },
    Stand {
        tile: Vec2::new(2.5, 4.4),
        faces: Vec2::NEG_ONE,
        beside: (CHAIR, 1),
    },
    Stand {
        tile: Vec2::new(2.5, 3.6),
        faces: Vec2::NEG_X,
        beside: (CRATE, 0),
    },
];

const NOTICES: f32 = 4.5;
const FALLS_BEHIND: f32 = 1.8;
const CATCHES_UP: f32 = 1.3;
const WALKING_SPEED: f32 = 2.6;
/// In pixels.
const SITS_LOWER: f32 = 9.0;
const FEELS_THE_WALL_SECONDS: f32 = 10.0;
const MENDS_SOMETHING: f32 = 0.4;
const ASK_SECONDS: f32 = 0.8;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Stage {
    #[default]
    Waiting,
    Following,
    Aboard,
    /// On her way to the door, because she was asked to get off.
    Leaving,
    PutOff,
}

/// What a run knows about her.
#[derive(Default, Debug)]
pub struct Guest {
    stage: Stage,
    /// How many stops she has waited at.
    waited: u32,
    /// How many lines of the first meeting the player has heard.
    heard: usize,
    /// How often she was spoken to since the last tunnel.
    spoken: usize,
    /// Tunnels passed with her aboard.
    tunnels: usize,
    /// She only knows what happened up to the evening she came aboard.
    pub wrong: bool,
    /// She came aboard with the player on her back.
    carried_player: bool,
    /// Where she stands since the last tunnel, until the train stops.
    stand: Option<usize>,
    last_stand: Option<usize>,
}

impl Guest {
    pub fn is_aboard(&self) -> bool {
        matches!(self.stage, Stage::Aboard | Stage::Leaving)
    }

    /// Before the first tunnel there is nothing to notice.
    fn is_late(&self) -> bool {
        self.wrong && self.tunnels > 0
    }

    /// Whether something that hides at this place would stand in her way.
    pub fn is_near(&self, tile: Vec2) -> bool {
        let stand = self.stand.map(|stand| STANDS[stand].tile);
        self.is_aboard()
            && [Some(SEAT), Some(BY_THE_DOOR), stand]
                .into_iter()
                .flatten()
                .any(|place| place.distance(tile) < 0.8)
    }

    fn tell_about_herself(&mut self) -> &'static str {
        let line = MEETING[self.heard.min(MEETING.len() - 1)];
        self.heard = (self.heard + 1).min(MEETING.len());
        line
    }

    /// Where she wants to be aboard, and which way she looks there.
    fn place_aboard(&self, docked: bool) -> (Vec2, Vec2) {
        match self.stand {
            _ if self.stage == Stage::Leaving => (DOORSTEP, Vec2::X),
            _ if docked => (BY_THE_DOOR, Vec2::X),
            Some(stand) => (STANDS[stand].tile, STANDS[stand].faces),
            None => (SEAT, Vec2::Y),
        }
    }
}

impl Run {
    /// What holding the key on her does.
    pub fn guest_offer(&self) -> Option<&'static str> {
        match self.guest.stage {
            Stage::Waiting if self.guest.heard > 0 => Some("Take her along"),
            Stage::Aboard if matches!(self.journey, Journey::Docked(_)) => {
                Some("Ask her to get off")
            }
            _ => None,
        }
    }

    fn ask_guest(&mut self) -> &'static str {
        let guest = &mut self.guest;
        let nth = guest.spoken;
        guest.spoken += 1;
        match guest.stage {
            Stage::Waiting | Stage::Following => guest.tell_about_herself(),
            _ if guest.tunnels == 0 => match nth {
                0 if guest.carried_player => CARRIED,
                1.. if guest.heard < MEETING.len() => guest.tell_about_herself(),
                _ => WARM,
            },
            _ if guest.wrong => MEETING[nth % guest.heard],
            Stage::Leaving | Stage::PutOff => GOODBYE,
            Stage::Aboard if nth == 0 => WORK[(guest.tunnels - 1) % WORK.len()],
            Stage::Aboard => match self.journey {
                Journey::Leg { to, .. } => about(to),
                Journey::Rolling => NO_COURSE,
                Journey::Docked(_) => AT_A_STOP,
            },
        }
    }

    /// What she does in the dark of a tunnel. Says whether something moved to another spot with her.
    pub fn pass_tunnel_with_guest(
        &mut self,
        near_player: &impl Fn(BelongingId, usize) -> bool,
    ) -> bool {
        if self.guest.stage != Stage::Aboard {
            return false;
        }
        self.guest.tunnels += 1;
        self.guest.spoken = 0;
        if !self.guest.wrong {
            return false;
        }
        let is_free = |tile: Vec2| {
            (0..BELONGINGS.len())
                .filter(|&id| self.has(id))
                .all(|id| self.place(id).tile.distance(tile) > 0.6)
        };
        let can_move = |(id, spot): (BelongingId, usize)| {
            self.has(id) && !self.is_disguised_as(id) && !self.shifted.contains(&(id, spot))
        };
        // Best where something can move next to her, and then where she did not stand last time.
        let ranked: Vec<(usize, (bool, bool))> = STANDS
            .iter()
            .enumerate()
            .filter(|(_, stand)| {
                let (id, spot) = stand.beside;
                !near_player(id, spot) && is_free(stand.tile)
            })
            .map(|(index, stand)| {
                let is_new = self.guest.last_stand != Some(index);
                (index, (can_move(stand.beside), is_new))
            })
            .collect();
        let best = ranked.iter().map(|&(_, rank)| rank).max();
        let good = ranked.iter().filter(|&&(_, rank)| Some(rank) == best);
        let Some(&(index, (moves, _))) = self.rng.choice(good.collect::<Vec<_>>()) else {
            return false;
        };
        self.guest.stand = Some(index);
        self.guest.last_stand = Some(index);
        if moves {
            let (id, spot) = STANDS[index].beside;
            self.shift(id, spot);
        }
        moves
    }
}

/// Her figure.
#[derive(Component, Default)]
pub struct Body {
    facing: Vec2,
    stride: f32,
    sits: bool,
    /// Where the player has walked while she follows.
    trail: Vec<Vec2>,
    docked: bool,
    tunnels: usize,
    since_tunnel: f32,
}

impl Body {
    /// Returns whether she has arrived.
    fn walk(&mut self, pos: &mut Pos, to: Vec2, step: f32) -> bool {
        let way = to - pos.tile;
        if way.length() <= step.max(0.01) {
            pos.tile = to;
            return true;
        }
        pos.tile += way.normalize() * step;
        self.facing = way;
        self.stride += step * 2.6;
        self.sits = false;
        false
    }

    fn stand(&mut self, facing: Vec2) {
        self.facing = facing;
        self.stride = 0.0;
        self.sits = false;
    }

    fn sit(&mut self, facing: Vec2) {
        self.stand(facing);
        self.sits = true;
    }
}

/// She waits at the second stop of a run, and at one more if nobody spoke to her there. She only comes
/// to somebody who travels alone.
pub fn spawn_guest(commands: &mut Commands, art: &Art, run: &mut Run, stop: Stop, offset: f32) {
    if run.is_together() {
        return;
    }
    let guest = &mut run.guest;
    let is_known = guest.stage != Stage::Waiting || guest.heard > 0;
    if run.trips == 0 || is_known || guest.waited == 2 {
        return;
    }
    guest.waited += 1;
    let tile = waiting_place(stop) + Vec2::Y * offset;
    commands.spawn((
        crate::InRun,
        AtStop,
        Body::default(),
        Treads::default(),
        Action::Guest,
        Pos { tile, height: 0.0 },
        Layer::NearSide,
        art.sprite(Look::Traveller {
            direction: 1,
            frame: 3,
        }),
    ));
}

/// Letting go of the key talks to her. Holding it takes her along, or puts her off.
pub fn talk(
    mut commands: Commands,
    time: Res<Time>,
    menus: Res<Menus>,
    blackout: Res<Blackout>,
    player: Single<(&Player, &Controls, &mut Target)>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut pressed_here: Local<bool>,
) {
    let (player, controls, mut target) = player.into_inner();
    let who = player.who;
    let Some(entity) = target.entity.filter(|_| {
        target.action == Some(Action::Guest) && !menus.holds(who) && !blackout.is_running()
    }) else {
        *pressed_here = false;
        return;
    };
    *pressed_here |= controls.grab.just;
    if !*pressed_here {
        return;
    }
    if controls.grab.held {
        if run.guest_offer().is_none() {
            return;
        }
        target.held_by = Some(Button::Use);
        target.held += time.delta_secs() / ASK_SECONDS;
        if target.held < 1.0 {
            return;
        }
        let (stage, answer) = match run.guest.stage {
            Stage::Waiting => (Stage::Following, Say::by(NAME, TAKEN)),
            _ => (Stage::Leaving, Say::new("She nods and picks up her case.")),
        };
        run.guest.stage = stage;
        commands.entity(entity).remove::<Action>();
        say.write(answer);
    } else {
        cues.write(By(who, Cue::LookAt));
        say.write(Say::by(NAME, run.ask_guest()));
    }
    target.held = 0.0;
    *pressed_here = false;
}

/// Something she has mended and left for the player.
pub fn take_gift(
    mut commands: Commands,
    menus: Res<Menus>,
    player: Single<(&Player, &Controls, &Target)>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
) {
    let (player, controls, target) = *player;
    if let (Some(entity), Some(Action::Gift)) = (target.entity, target.action)
        && controls.grab.just
        && !menus.holds(player.who)
    {
        run.scrap += 1;
        commands.entity(entity).despawn();
        cues.write(By(player.who, Cue::PickUp));
        say.write(Say::new("A pipe clamp, mended with wire. 1 scrap."));
    }
}

fn leave_beside_seat(commands: &mut Commands, art: &Art, look: Look, thing: impl Bundle) {
    commands.spawn((
        crate::InRun,
        Pos {
            tile: BESIDE_SEAT,
            height: FLOOR,
        },
        Layer::Train,
        art.sprite(look),
        thing,
    ));
}

pub fn move_guest(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    blackout: Res<Blackout>,
    mut run: ResMut<Run>,
    mut ground: ResMut<Ground>,
    player: Single<(&Player, &Pos), Without<Body>>,
    strangers: Query<&Stranger>,
    actions: Query<&Action>,
    guest: Option<Single<(Entity, &mut Body, &mut Pos)>>,
) {
    let Some(guest) = guest else {
        return;
    };
    let (entity, mut body, mut pos) = guest.into_inner();
    let (player, player_pos) = *player;
    let dt = time.delta_secs().min(0.05);
    let to_player = player_pos.tile - pos.tile;
    let docked = matches!(run.journey, Journey::Docked(_));
    let has_arrived = docked && !body.docked;
    body.docked = docked;
    let seat = SEAT.floor().as_ivec2();
    match run.guest.stage {
        Stage::Waiting if player.aboard || to_player.length() > NOTICES => body.sit(Vec2::ONE),
        Stage::Waiting => body.stand(to_player),
        Stage::Following if player.aboard => {
            run.guest.stage = Stage::Aboard;
            run.guest.wrong = run.rng.bool();
            run.guest.spoken = 0;
            run.guest.carried_player = blackout.is_running();
            *pos = Pos {
                tile: BY_THE_DOOR,
                height: FLOOR,
            };
            body.stand(Vec2::NEG_Y);
            commands
                .entity(entity)
                .remove::<AtStop>()
                .insert((Layer::Train, Action::Guest));
        }
        Stage::Following => {
            let distance = to_player.length();
            let is_walking = body.stride > 0.0;
            if distance < CATCHES_UP {
                body.trail.clear();
                body.stand(to_player);
                return;
            }
            let last = body.trail.last();
            if last.is_none_or(|last| last.distance(player_pos.tile) > 0.3) {
                body.trail.push(player_pos.tile);
            }
            if !is_walking && distance < FALLS_BEHIND {
                body.stand(to_player);
                return;
            }
            let hurry = if distance > 2.5 { 1.2 } else { 1.0 };
            let next = body.trail[0];
            if body.walk(
                &mut pos,
                next,
                run.crew[player.who].walking_speed() * hurry * dt,
            ) {
                body.trail.remove(0);
            }
        }
        Stage::Aboard | Stage::Leaving => {
            ground.aboard_blocked.insert(seat);
            body.since_tunnel += dt;
            if has_arrived {
                run.guest.stand = None;
                let is_mending = run.guest.tunnels > 0
                    && !run.guest.wrong
                    && !actions.iter().any(|action| *action == Action::Gift);
                if is_mending && run.rng.f32() < MENDS_SOMETHING {
                    leave_beside_seat(&mut commands, &art, Look::ScrapSack, Action::Gift);
                }
            }
            let (place, faces) = run.guest.place_aboard(docked);
            if body.tunnels != run.guest.tunnels {
                body.tunnels = run.guest.tunnels;
                body.since_tunnel = 0.0;
                pos.tile = place;
            }
            if run.guest.stage == Stage::Leaving && (pos.tile == place || !docked) {
                run.guest.stage = Stage::PutOff;
                *pos = Pos {
                    tile: OUTSIDE_DOOR,
                    height: 0.0,
                };
                commands
                    .entity(entity)
                    .insert((AtStop, Layer::NearSide, Action::Guest));
                ground.aboard_blocked.remove(&seat);
                if !run.guest.wrong {
                    let flare = (Dropped(Loot::Flare), Action::PickUp);
                    leave_beside_seat(&mut commands, &art, Look::FlareStick, flare);
                }
                return;
            }
            // In a fight she stays where she is and makes herself small.
            if strangers.iter().any(|stranger| stranger.aboard) {
                let facing = body.facing;
                if run.guest.is_late() {
                    body.stand(facing);
                } else {
                    body.sit(facing);
                }
                return;
            }
            let next = ground.next_step(pos.tile, place, true).unwrap_or(place);
            if !body.walk(&mut pos, next, WALKING_SPEED * dt) || pos.tile != place {
                return;
            }
            let feels_the_wall = body.tunnels > 0 && body.since_tunnel < FEELS_THE_WALL_SECONDS;
            match place {
                SEAT if feels_the_wall => body.stand(Vec2::NEG_Y),
                SEAT => body.sit(faces),
                _ => body.stand(faces),
            }
        }
        Stage::PutOff => {
            if !docked || body.walk(&mut pos, ON_THE_PLATFORM, WALKING_SPEED * dt) {
                body.stand(to_player);
            }
        }
    }
}

pub fn pose_guest(art: Res<Art>, guest: Option<Single<(&Body, &mut Sprite, &mut Anchor)>>) {
    let Some(guest) = guest else {
        return;
    };
    let (body, mut sprite, mut anchor) = guest.into_inner();
    let look = Look::Traveller {
        direction: direction_index(body.facing),
        frame: if body.sits {
            3
        } else {
            [0, 1, 0, 2][body.stride as usize % 4]
        },
    };
    art.repaint(look, Color::WHITE, &mut sprite, &mut anchor);
}

pub fn breathe(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    guest: Option<Single<(&Body, &Pos, &Layer)>>,
    mut next: Local<f32>,
) {
    let Some(guest) = guest else {
        return;
    };
    let (body, pos, layer) = *guest;
    *next -= time.delta_secs();
    let is_cold = breath_shows(run.guest.is_aboard(), pos.tile, &run);
    if *next > 0.0 || !is_cold || run.guest.is_late() {
        return;
    }
    *next = 2.2;
    let mouth = Pos {
        height: pos.height - if body.sits { SITS_LOWER } else { 0.0 },
        ..*pos
    };
    let facing = body.facing.normalize_or(Vec2::ONE);
    breathe_out(&mut commands, &art, mouth, facing, *layer);
}

/// Shakes with cold, a pixel to the side in short fits. Runs after the sprites have been placed.
pub fn shiver(time: Res<Time>, run: Res<Run>, guest: Option<Single<&mut Transform, With<Body>>>) {
    let seconds = time.elapsed_secs();
    let shakes = seconds % 2.6 < 0.5 && ((seconds * 24.0) as u32).is_multiple_of(2);
    if let Some(mut transform) = guest
        && shakes
        && !run.guest.is_aboard()
    {
        transform.translation.x += 1.0;
    }
}
