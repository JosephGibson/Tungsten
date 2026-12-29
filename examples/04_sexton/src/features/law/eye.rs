//! The law's eye (SX35): who has an eye on him, of those who carry what they
//! see to the law, and what of that he can know.
//!
//! He knows of a look by seeing whose it is, so one out of his own sight has no
//! eye here and his mark does not count them. He knows an offence was seen
//! where he saw them see it, which they then carry with them ([`Caught`]): one
//! who had it of another, or who watched him from the dark, looks no different
//! to him from anyone else. Once the law is after him it no longer matters who
//! looks, and his mark alone says that.

use serde::{Deserialize, Serialize};
use tungsten::core::lighting::{light_level, luma};
use tungsten::core::{AmbientLight, Entity, PrefabRegistry, Time, World};
use tungsten::kit::{Health, Perception, Relations, Tags, Witnessed, centre_of};

use super::search::{self, Want};
use super::{Known, KnownAct, LAW, Offences, Standing};
use super::{edicts, hours, now, offence, prior, standing};
use crate::features::hud::marks::Mark;
use crate::features::parish::{self, Grade, capital};
use crate::features::{people, sexton};

/// The mark's name in the column, and the signs it hangs with: an eye, and a
/// hand bell once he is sought.
pub const EYE: &str = "eye";
const BELL: &str = "sought";

/// The name a save holds [`Caught`] under.
pub const CAUGHT: &str = "caught";

/// Who sees for the law, or would tell it.
const WATCHERS: [&str; 3] = [people::TEAM, LAW, prior::TEAM];

/// The prefab whose sight says what the dark is: the law's own, whose rule
/// every sight in the game has.
const WARDEN: &str = "warden";

/// On one who saw him break an edict, as he saw them do it: the numbers of
/// those acts, which a save keeps with them.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Caught(Vec<u64>);

/// One with an eye on him, whom he sees; and by its ID the edict they saw him
/// break, while the law has yet to judge it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Look {
    pub who: Entity,
    pub saw: Option<String>,
}

/// The game seconds an act waits for his next look: a little over the time
/// between two of them.
const LOOK: f32 = 0.25;

/// Acts of his someone saw, and the seconds each still waits for him to see
/// that they did: whoever comes upon him may look before he does.
#[derive(Debug, Default)]
pub struct Waits(Vec<(Witnessed, f32)>);

/// Keeps with each witness of an act of his that some edict names that he saw
/// them see it, if he did, at the time or at his next look.
pub(super) fn note(world: &mut World, heard: &[Witnessed], waits: &mut Waits) {
    let him = sexton::entity(world);
    let his = |seen: &&Witnessed| {
        let named = edicts(world).any(|(_, edict)| edict.act == seen.act);
        seen.saw && Some(seen.actor) == him && named
    };
    let new = heard.iter().filter(his).map(|seen| (seen.clone(), LOOK));
    waits.0.extend(new);
    let step = world.get_resource::<Time>().map_or(0.0, Time::fixed_step);
    waits.0.retain_mut(|(seen, left)| {
        let sight = world.get::<Perception>(seen.actor);
        let knows = sight.is_some_and(|sight| sight.sees(seen.witness));
        if knows {
            catch(world, seen);
        }
        *left -= step;
        !knows && *left > 0.0
    });
}

/// Keeps with its witness that he saw them see it.
fn catch(world: &mut World, seen: &Witnessed) {
    let known = world.get::<Known>(seen.witness);
    let known = known.map_or(&[][..], |known| &known.acts);
    let still = |number: &u64| known.iter().any(|act| act.number == *number);
    let caught = world.get::<Caught>(seen.witness).cloned();
    let Caught(mut caught) = caught.unwrap_or_default();
    caught.retain(still);
    caught.push(seen.number);
    world.insert(seen.witness, Caught(caught));
}

/// Each of the town and of the law, and the Prior, who sees `him` now, as he
/// can see for himself. Nobody once the law is after him, nor once he is dead.
#[must_use]
pub fn looks(world: &World, him: Entity) -> Vec<Look> {
    let sight = world.get::<Perception>(him);
    let dead = world.get::<Health>(him).is_some_and(Health::is_dead);
    let Some(sight) = sight.filter(|_| !dead && search::wanted(world, him).is_none()) else {
        return Vec::new();
    };
    let standing = standing(world);
    let all = world.query::<(Entity, &Tags, &Perception)>();
    let watch = all.filter(|(who, tags, eye)| {
        WATCHERS.iter().any(|team| tags.has(team)) && eye.sees(him) && sight.sees(*who)
    });
    let look = |who| Look {
        who,
        saw: saw(world, &standing, him, who),
    };
    watch.map(|(who, ..)| look(who)).collect()
}

/// The edict that the newest act of `him` `who` was [`Caught`] seeing breaks,
/// of those they still remember and the law has yet to judge.
fn saw(world: &World, standing: &[Standing], him: Entity, who: Entity) -> Option<String> {
    let caught = &world.get::<Caught>(who)?.0;
    let keep = world.get::<Relations>(who)?.keep();
    let keep = keep.map(|keep| hours(world, f64::from(keep)));
    let now = now(world);
    let offences = world.get::<Offences>(him);
    let remembered = |act: &&KnownAct| {
        caught.contains(&act.number) && keep.is_none_or(|keep| now.saturating_sub(act.at) < keep)
    };
    let acts = world.get::<Known>(who)?.acts.iter().rev();
    acts.filter(remembered).find_map(|act| {
        let act = (act.act.as_str(), act.at);
        let counts =
            |edict: &Standing| offences.is_some_and(|offences| edict.counts(world, offences, act));
        let mut standing = standing.iter();
        let broken = standing.find(|edict| edict.forbids(world, act, him, who) && !counts(edict));
        broken.map(|edict| edict.id.to_owned())
    })
}

/// Whether he stands in light enough to be seen from afar.
fn lit(world: &World, him: Entity) -> bool {
    let prefabs = world.get_resource::<PrefabRegistry>();
    let sight = prefabs.and_then(|prefabs| prefabs.get(WARDEN)?.components.get("perception"));
    let below = sight.and_then(|sight| sight["sight"]["dark"]["below"].as_f64());
    let ambient = world.get_resource::<AmbientLight>();
    let ambient = ambient.map_or(1.0, |ambient| luma(ambient.0));
    let light = centre_of(world, him).map(|at| ambient + light_level(world, at));
    below
        .zip(light)
        .is_some_and(|(below, light)| light >= below as f32)
}

/// The mark at the head of his column: that he stands in the light, that he is
/// seen, that he was seen at an offence, or that he is sought, and for what.
/// `None` in the dark with nobody on him.
#[must_use]
pub fn mark(world: &World, him: Entity) -> Option<Mark> {
    let words = &parish::data(world)?.hud;
    let says = |name: &str, edict: &str| {
        let what = offence(world, edict);
        words
            .word(&format!("mark.{EYE}.{name}"))
            .replace("{what}", what)
    };
    let (sign, grade, words) = match search::wanted(world, him) {
        Some(Want::Arrest) => (BELL, Grade::Once, says("arrest", "")),
        Some(Want::Confront) => {
            let kept = world.get::<Offences>(him).into_iter();
            let mut kept = kept.flat_map(|offences| &offences.kept);
            let open = kept.find(|kept| kept.answered.is_none());
            let edict = open.map_or("", |open| open.edict.as_str());
            (BELL, Grade::Once, says("sought", edict))
        }
        None => {
            let looks = looks(world, him);
            match looks.iter().find_map(|look| look.saw.as_deref()) {
                Some(edict) => (EYE, Grade::Once, says("saw", edict)),
                None if !looks.is_empty() => (EYE, Grade::Mind, says("seen", "")),
                None if lit(world, him) => (EYE, Grade::Noted, says("lit", "")),
                None => return None,
            }
        }
    };
    Some(Mark {
        stat: EYE.to_owned(),
        sign: sign.to_owned(),
        grade,
        words: capital(&words),
    })
}
