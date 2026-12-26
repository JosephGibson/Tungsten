//! The sixteen skills (SX2, SX12): four a slot and one at a time, what he
//! sets kept in a save, what a use of each burns, and what each does to what
//! it lands on, him with it. A skill more is a file.

use std::path::PathBuf;

use example_04_sexton::features::graft;
use example_04_sexton::features::harm;
use example_04_sexton::features::parish;
use example_04_sexton::features::skills::{self, Chosen};
use example_04_sexton::save;
use example_04_sexton::shell::RunStart;
use tungsten::core::components::Light;
use tungsten::core::{Entity, Position, StagedLoad, Transform, Vec2};
use tungsten::kit::build::explain_hit;
use tungsten::kit::{
    Abilities, DamageRequest, Effects, Health, KitExplain, Mind, Modifier, Navigator, Pattern,
    Perception, Projectile, Stats, Tags, Used, kill,
};
use tungsten::testing::UiHarness;

use super::graft::wear;
use super::skills::{Watch, famish, level, press, refusal, set};
use super::{
    at, foe, hale, harness, hud_reads, mend, player_entity, probe, quiet_site, set_value, start,
    start_with, stat, step_until, tagged, to_site, value,
};

/// The four of a slot, each with what a use burns, or for the forbidden adds.
type Four = [(&'static str, f64); 4];

/// Every slot, its fuel and the four that may stand in it.
const SLOTS: [(&str, &str, Four); 4] = [
    (
        "saw",
        "stamina",
        [
            ("saw", 3.0),
            ("scythe", 5.0),
            ("spade", 4.0),
            ("mallet", 6.0),
        ],
    ),
    (
        "gun",
        "supply",
        [
            ("gun", 1.0),
            ("nails", 2.0),
            ("scatter", 2.0),
            ("flare", 1.0),
        ],
    ),
    (
        "rite",
        "faith",
        [
            ("litany", 0.25),
            ("hallow", 0.3),
            ("toll", 0.35),
            ("vigil", 0.25),
        ],
    ),
    (
        "pit",
        "corruption",
        [
            ("wrack", 0.12),
            ("maw", 0.15),
            ("rising", 0.2),
            ("veil", 0.15),
        ],
    ),
];

/// The graft each slot's skills are done with, a machine for it that moves
/// neither its heat nor a price, and the heat of a point burned.
const PARTS: [(&str, &str, f64); 4] = [
    ("arm_right", "iron_arm", 0.067),
    ("arm_left", "iron_arm", 0.25),
    ("torso", "plated_ribs", 2.0),
    ("head", "two_lenses", 3.34),
];

/// Him on a site with no foe but the test's, starved so his flesh regains
/// nothing.
fn out() -> UiHarness {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    famish(&mut harness);
    harness
}

/// Sets `name` with no foe near and presses its slot's key at `ground`.
fn use_it(harness: &mut UiHarness, watch: &mut Watch, name: &str, ground: Vec2) {
    let slot = SLOTS
        .iter()
        .find(|(.., four)| four.iter().any(|(own, _)| *own == name));
    let action = format!("skill_{}", slot.expect("one of the sixteen").0);
    skills::systems::put(harness.world_mut(), name).expect("it is his");
    watch.hits();
    let used = press(harness, watch, &action, ground);
    assert_eq!(used, [name], "{:?}", refusal(harness));
}

/// Steps `frames` and takes the hits on others meanwhile, by target.
fn struck(harness: &mut UiHarness, watch: &mut Watch, frames: u32) -> Vec<(Entity, Vec<String>)> {
    for _ in 0..frames {
        watch.step(harness);
    }
    watch.hits()
}

/// What `foe` has left of its health; none once it is dead.
fn left(harness: &UiHarness, foe: Entity) -> f32 {
    let health = harness.world().get::<Health>(foe);
    health.map_or(0.0, Health::current)
}

/// A body he has raised.
fn thrall(harness: &UiHarness) -> Option<Entity> {
    let mut tagged = harness.world().query::<(Entity, &Tags)>();
    let found = tagged.find(|(_, tags)| tags.has("team.thrall"));
    found.map(|(entity, _)| entity)
}

fn place(harness: &UiHarness, of: Entity) -> Vec2 {
    harness.world().get::<Position>(of).expect("a body").0
}

/// A starveling with nothing in its head at `off` from him: it stands.
fn dummy(harness: &mut UiHarness, off: Vec2) -> Entity {
    let starveling = foe(harness, "starveling", off);
    let world = harness.world_mut();
    world.remove_component::<Mind>(starveling);
    world.remove_component::<Pattern>(starveling);
    world.remove_component::<Navigator>(starveling);
    starveling
}

#[test]
fn a_slot_holds_one_of_its_four_and_its_key_fires_that_one() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    famish(&mut harness);
    let stands = |harness: &UiHarness, slot: &str| {
        let read = probe(harness, "sexton", tungsten::core::save::Value::Null);
        read["skills"][slot].as_str().map(str::to_owned)
    };
    for (slot, _, four) in &SLOTS {
        assert_eq!(stands(&harness, slot).as_deref(), Some(four[0].0));
        let family = skills::family(harness.world(), slot);
        let mut own: Vec<&str> = four.iter().map(|(name, _)| *name).collect();
        own.sort_unstable();
        assert_eq!(family, own, "{slot}");
    }
    let east = at(&harness) + Vec2::new(60.0, 0.0);
    let mut watch = Watch::default();
    set(&mut harness, "stamina", 10.0);
    assert!(skills::choose(harness.world_mut(), "scythe"));
    assert_eq!(stands(&harness, "saw").as_deref(), Some("scythe"));
    assert_eq!(
        press(&mut harness, &mut watch, "skill_saw", east),
        ["scythe"]
    );
    assert_eq!(level(&harness, "stamina"), 5.0);
    // Each keeps its own cooldown through a swap.
    assert!(skills::choose(harness.world_mut(), "saw"));
    assert_eq!(press(&mut harness, &mut watch, "skill_saw", east), ["saw"]);
    assert!(skills::choose(harness.world_mut(), "scythe"));
    assert_eq!(press(&mut harness, &mut watch, "skill_saw", east), [""; 0]);
    let named = ("scythe".to_owned(), "stamina".to_owned(), Used::NotReady);
    assert_eq!(refusal(&harness), Some(named));
    harness.step(1);
    assert_eq!(hud_reads(&harness, "foot")[0], "The scythe: not ready");
    // Nothing but a skill of his, and nothing with a foe in his sight.
    for name in ["claw", "sprint", "nonsense"] {
        assert!(!skills::choose(harness.world_mut(), name), "{name}");
    }
    let mut harness = out();
    let starveling = foe(&mut harness, "starveling", Vec2::new(60.0, 0.0));
    step_until(&mut harness, 30, "his sight of it", |harness| {
        let sight = harness.world().get::<Perception>(player_entity(harness));
        sight.is_some_and(|sight| sight.sees(starveling))
    });
    assert!(!skills::choose(harness.world_mut(), "scythe"));
    kill(harness.world_mut(), starveling);
    step_until(&mut harness, 120, "it is gone", |harness| {
        !harness.world().is_alive(starveling)
    });
    harness.step(30);
    assert!(skills::choose(harness.world_mut(), "scythe"));
}

/// Each of the sixteen fires on its slot's key and burns its fuel by its own
/// cost, a forbidden one adding to it.
#[test]
fn each_of_the_sixteen_burns_its_slots_fuel_by_its_own_cost() {
    let mut harness = out();
    let body = foe(&mut harness, "remains", Vec2::new(0.0, 60.0));
    harness.step(2);
    let sexton = player_entity(&harness);
    let mut watch = Watch::default();
    let slots = parish::data(harness.world())
        .expect("the parish")
        .skills
        .clone();
    for (slot, fuel, four) in SLOTS {
        let row = slots.iter().find(|row| row.slot == slot).expect("a slot");
        assert_eq!(
            (row.fuel.as_str(), row.cap.is_some()),
            (fuel, slot == "pit")
        );
        for (name, burns) in four {
            let full = [
                ("supply", 6.0),
                ("stamina", 10.0),
                ("faith", 0.5),
                ("corruption", 0.1),
            ];
            for (stat, to) in full {
                set(&mut harness, stat, to);
            }
            let own = skills::burns(harness.world(), sexton, row, name);
            assert!((own - burns).abs() < 1e-6, "{name}: {own} of {burns}");
            let before = level(&harness, fuel);
            let ahead = at(&harness) + Vec2::new(0.0, 60.0);
            use_it(&mut harness, &mut watch, name, ahead);
            harness.step(2);
            let moved = level(&harness, fuel) - before;
            let want = if slot == "pit" { burns } else { -burns };
            assert!((moved - want).abs() < 1e-4, "{name}: {moved} of {want}");
            harness.step(50);
        }
    }
    assert!(!harness.world().is_alive(body), "the rising took it");
    assert!(thrall(&harness).is_some());
}

/// A use heats the part it is done with by what it burned, once, however many
/// rounds it fires.
#[test]
fn a_use_heats_its_part_once_by_what_it_burned() {
    let mut harness = out();
    foe(&mut harness, "remains", Vec2::new(0.0, 60.0));
    harness.step(2);
    let sexton = player_entity(&harness);
    let mut watch = Watch::default();
    for ((.., four), (part, base, by)) in SLOTS.into_iter().zip(PARTS) {
        assert!(wear(&mut harness, base, &[], part), "{base} at {part}");
        for (name, burns) in four {
            set(&mut harness, "stamina", 10.0);
            for (fuel, to) in [("supply", 6.0), ("faith", 0.5), ("corruption", 0.1)] {
                set_value(&mut harness, sexton, fuel, to);
            }
            graft::systems::cool(harness.world_mut());
            let ahead = at(&harness) + Vec2::new(0.0, 60.0);
            use_it(&mut harness, &mut watch, name, ahead);
            // Half a second: a burst's last round is out, and it has cooled
            // by 0.03.
            harness.step(30);
            let effects = harness.world().get::<Effects>(sexton).expect("his");
            let heat = effects.intensity(&format!("heat_{part}")).unwrap_or(0.0);
            let less = by * burns - f64::from(heat);
            assert!((0.0..0.04).contains(&less), "{name}: {heat} at {part}");
            harness.step(24);
        }
    }
}

#[test]
fn what_he_sets_is_saved_and_an_old_save_learns_what_it_lacks() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    for name in ["mallet", "flare", "toll", "veil"] {
        assert!(skills::choose(harness.world_mut(), name));
    }
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(&mut harness, RunStart::from(saved.clone()));
    let sexton = player_entity(&harness);
    let chosen = harness.world().get::<Chosen>(sexton).expect("kept");
    let set: Vec<(&str, &str)> = chosen
        .0
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    assert_eq!(
        set,
        [
            ("gun", "flare"),
            ("pit", "veil"),
            ("rite", "toll"),
            ("saw", "mallet")
        ]
    );
    // A skill more is a file, and a run saved before it has it.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/skill.json");
    let mut staged = StagedLoad::new();
    staged
        .add_data(harness.world(), "abilities", "sickle", path)
        .expect("it loads");
    staged.commit(harness.world_mut()).expect("it commits");
    start_with(&mut harness, RunStart::from(saved));
    famish(&mut harness);
    set_full(&mut harness);
    assert!(skills::choose(harness.world_mut(), "sickle"));
    let mut watch = Watch::default();
    let east = at(&harness) + Vec2::new(60.0, 0.0);
    assert_eq!(
        press(&mut harness, &mut watch, "skill_saw", east),
        ["sickle"]
    );
    assert_eq!(level(&harness, "stamina"), 8.0);
    let sexton = player_entity(&harness);
    let his = harness.world().get::<Abilities>(sexton).expect("his");
    assert_eq!(his.names().filter(|name| *name == "sickle").count(), 1);
}

fn set_full(harness: &mut UiHarness) {
    for (fuel, to) in [
        ("stamina", 10.0),
        ("supply", 12.0),
        ("faith", 1.0),
        ("corruption", 0.0),
    ] {
        set(harness, fuel, to);
    }
}

/// One skill a fuel resolves as `explain_hit` prints it.
#[test]
fn one_skill_a_fuel_reads_as_its_hit_explains() {
    let mut harness = out();
    harness.world_mut().insert_resource(KitExplain::new());
    // Half again on every blow of his, as a graft's line gives it.
    let sexton = player_entity(&harness);
    let stats = harness.world_mut().get_mut::<Stats>(sexton).expect("his");
    assert!(stats.add_modifier("damage_dealt", "the.test", Modifier::Pct(0.5)));
    let mut watch = Watch::default();
    for (name, kind, amount) in [
        ("scythe", "cut", 2.25),
        ("scatter", "shot", 4.5),
        ("toll", "toll", 0.75),
        ("wrack", "pit", 6.0),
    ] {
        set_full(&mut harness);
        let ahead = at(&harness) + Vec2::new(60.0, 0.0);
        let starveling = dummy(&mut harness, Vec2::new(28.0, 0.0));
        harness.step(2);
        let health = |harness: &UiHarness| {
            let health = harness.world().get::<Health>(starveling);
            health.map_or(0.0, Health::current)
        };
        let whole = health(&harness);
        use_it(&mut harness, &mut watch, name, ahead);
        let hits = struck(&mut harness, &mut watch, 20);
        assert!(!hits.is_empty(), "{name} lands");
        assert!(
            hits.iter()
                .all(|(on, kinds)| *on == starveling && *kinds == [kind])
        );
        let why = explain_hit(harness.world(), starveling, hits.len() - 1).expect("its record");
        assert_eq!(
            (why.source, why.killed),
            (
                Some(player_entity(&harness)),
                matches!(name, "scatter" | "wrack")
            )
        );
        let sheet = why.sheet.as_ref().expect("its sheet");
        assert_eq!(sheet.ability, name);
        // It prints his sheet and what it took. What he is lies between the
        // two, and the kit's record leaves that out.
        let printed = why.to_string();
        assert!(printed.contains(kind), "{name}: {printed}");
        assert!((why.amount - amount).abs() < 1e-5, "{name}: {printed}");
        let sheet: f64 = why.parts.iter().map(|part| part.before).sum();
        let blow = f64::from(amount);
        assert!((sheet * 1.5 - blow).abs() < 1e-5, "{name}: {printed}");
        let left = (whole - amount).max(0.0);
        assert!((health(&harness) - left).abs() < 1e-5, "{name}: {printed}");
        harness.world_mut().despawn(starveling);
        harness.step(2);
    }
}

/// The right arm's: all about him, a step and a reach, and a slow blow that
/// stills.
#[test]
fn the_scythe_goes_round_the_spade_steps_in_and_the_mallet_stills() {
    let mut harness = out();
    let mut watch = Watch::default();
    let here = at(&harness);
    let ahead = here + Vec2::new(60.0, 0.0);

    set_full(&mut harness);
    let four = [(30.0, 0.0), (-30.0, 0.0), (0.0, 30.0), (0.0, -30.0)];
    let round: Vec<Entity> = four
        .iter()
        .map(|&(x, y)| dummy(&mut harness, Vec2::new(x, y)))
        .collect();
    harness.step(2);
    use_it(&mut harness, &mut watch, "scythe", ahead);
    let on = struck(&mut harness, &mut watch, 30);
    let once = |starveling: &Entity| on.iter().filter(|(on, _)| on == starveling).count() == 1;
    assert!(on.len() == 4 && round.iter().all(once), "each once: {on:?}");
    let off = place(&harness, round[0]) - here;
    assert!(off.x > 36.0, "and pushed off him: {off}");
    for starveling in round {
        harness.world_mut().despawn(starveling);
    }

    set_full(&mut harness);
    let far = dummy(&mut harness, Vec2::new(50.0, 0.0));
    let beside = dummy(&mut harness, Vec2::new(20.0, 24.0));
    harness.step(2);
    let from = at(&harness);
    use_it(&mut harness, &mut watch, "spade", ahead);
    assert_eq!(
        struck(&mut harness, &mut watch, 30),
        [(far, vec!["cut".to_owned()])]
    );
    let went = at(&harness) - from;
    assert!(went.x > 12.0 && went.y.abs() < 1.0, "he steps in: {went}");
    for starveling in [far, beside] {
        if harness.world().is_alive(starveling) {
            harness.world_mut().despawn(starveling);
        }
    }

    // The mallet: a starveling it leaves standing claws at nobody for a while.
    set_full(&mut harness);
    let from = at(&harness);
    let starveling = foe(&mut harness, "starveling", Vec2::new(30.0, 0.0));
    hale(&mut harness, starveling, 9.0);
    harness.step(2);
    use_it(
        &mut harness,
        &mut watch,
        "mallet",
        from + Vec2::new(60.0, 0.0),
    );
    assert_eq!(watch.hits(), [], "it is still on its way");
    let hits = struck(&mut harness, &mut watch, 40);
    assert_eq!(hits, [(starveling, vec!["blow".to_owned()])]);
    assert!(tagged(&harness, starveling, "state.stilled"));
    mend(&mut harness);
    let stood = place(&harness, starveling);
    let was = harness
        .world()
        .get::<Health>(player_entity(&harness))
        .expect("his")
        .current();
    harness.step(50);
    assert!(tagged(&harness, starveling, "state.stilled"));
    assert!(
        (place(&harness, starveling) - stood).length() < 6.0,
        "it stands"
    );
    let now = harness
        .world()
        .get::<Health>(player_entity(&harness))
        .expect("his")
        .current();
    assert_eq!(was, now, "and takes nothing from him");
}

/// The left arm's: four in a row, seven at once near by, and a light where it
/// lands.
#[test]
fn the_nails_run_the_scatter_spreads_and_the_flare_stays_alight() {
    let mut harness = out();
    let mut watch = Watch::default();
    let here = at(&harness);
    set_full(&mut harness);
    let shots = |harness: &UiHarness| {
        let world = harness.world();
        world.query::<(Entity, &Projectile)>().count()
    };
    use_it(
        &mut harness,
        &mut watch,
        "nails",
        here + Vec2::new(0.0, 90.0),
    );
    let mut most = 0;
    for _ in 0..24 {
        most = most.max(shots(&harness));
        watch.step(&mut harness);
    }
    assert_eq!(most, 4);
    harness.step(40);
    use_it(
        &mut harness,
        &mut watch,
        "scatter",
        here + Vec2::new(0.0, 90.0),
    );
    assert_eq!(shots(&harness), 7);
    harness.step(60);
    assert_eq!(shots(&harness), 0, "spent by 120 px");

    let lights = |harness: &UiHarness| {
        let world = harness.world();
        let near = world.query::<(Entity, &Light, &Transform)>();
        let off = near.map(|(.., at)| (at.position - here).length());
        off.filter(|off| (150.0..240.0).contains(off)).count()
    };
    let before = lights(&harness);
    use_it(
        &mut harness,
        &mut watch,
        "flare",
        here + Vec2::new(0.0, 90.0),
    );
    harness.step(75);
    assert_eq!(lights(&harness), before + 1, "it lies there and burns");
    harness.step(12 * 60 + 60);
    assert_eq!(lights(&harness), before);
}

/// The torso's: ground a demon burns on and a man does not, a bell that
/// stills them all, and blows that fall light.
#[test]
fn hallowed_ground_burns_demons_the_bell_stills_and_the_vigil_bears_it() {
    let mut harness = out();
    let mut watch = Watch::default();
    let here = at(&harness);
    set_full(&mut harness);
    let starveling = dummy(&mut harness, Vec2::new(36.0, 0.0));
    let raider = foe(&mut harness, "raider", Vec2::new(-36.0, 0.0));
    harness.world_mut().remove_component::<Mind>(raider);
    harness.world_mut().remove_component::<Pattern>(raider);
    harness.step(2);
    use_it(&mut harness, &mut watch, "hallow", here);
    let hits = struck(&mut harness, &mut watch, 80);
    assert!(hits.len() >= 2, "{hits:?}");
    assert!(
        hits.iter()
            .all(|(on, kinds)| *on == starveling && *kinds == ["hallow"])
    );
    assert_eq!(
        (
            left(&harness, raider),
            value(&harness, player_entity(&harness), "faith") < 1.0
        ),
        (2.0, true)
    );
    let sexton = player_entity(&harness);
    let his = harness.world().get::<Health>(sexton).expect("his");
    assert_eq!(his.current(), his.max(), "nor him");
    if harness.world().is_alive(starveling) {
        harness.world_mut().despawn(starveling);
    }

    set_full(&mut harness);
    let starveling = dummy(&mut harness, Vec2::new(0.0, 80.0));
    harness.step(2);
    let ahead = here + Vec2::new(0.0, 60.0);
    use_it(&mut harness, &mut watch, "toll", ahead);
    let first = struck(&mut harness, &mut watch, 3);
    assert!(
        first.iter().all(|(on, _)| *on == raider),
        "the near one first"
    );
    struck(&mut harness, &mut watch, 12);
    for foe in [starveling, raider] {
        assert!(tagged(&harness, foe, "state.stilled"));
    }

    set_full(&mut harness);
    mend(&mut harness);
    use_it(&mut harness, &mut watch, "vigil", here);
    harness.step(2);
    let was = harness
        .world()
        .get::<Health>(sexton)
        .expect("his")
        .current();
    DamageRequest::new(sexton, 2.0).apply(harness.world_mut());
    let now = harness
        .world()
        .get::<Health>(sexton)
        .expect("his")
        .current();
    assert!((was - now - 0.8).abs() < 1e-4, "{was} to {now}");
    harness.step(4 * 60);
    assert!(!tagged(&harness, sexton, "state.vigil"));
}

/// The head's: a mouth in the ground that spares nobody, a stranger raised
/// and laid down again, and a time in no one's sight.
#[test]
fn the_maw_holds_him_too_the_rising_ends_and_the_veil_hides() {
    let mut harness = out();
    let mut watch = Watch::default();
    let here = at(&harness);
    let sexton = player_entity(&harness);
    set_full(&mut harness);
    let starveling = dummy(&mut harness, Vec2::new(90.0, 0.0));
    harness.step(2);
    use_it(&mut harness, &mut watch, "maw", here + Vec2::new(60.0, 0.0));
    let hits = struck(&mut harness, &mut watch, 70);
    let pit = |hit: &(Entity, Vec<String>)| hit.0 == starveling && hit.1 == ["pit"];
    assert!(hits.len() >= 2 && hits.iter().all(pit), "{hits:?}");
    let speed = |harness: &UiHarness| {
        let stats = harness.world().get::<Stats>(starveling);
        stats.and_then(|stats| stats.get(Stats::MOVE_SPEED))
    };
    assert_eq!(speed(&harness), Some(47.5), "half of its own");
    let his = |harness: &UiHarness| {
        harness
            .world()
            .get::<Health>(sexton)
            .expect("his")
            .current()
    };
    assert_eq!(his(&harness), stat(&harness, "max_health"));
    tungsten::core::physics::teleport(harness.world_mut(), sexton, here + Vec2::new(80.0, 0.0));
    harness.step(40);
    assert!(
        his(&harness) < stat(&harness, "max_health"),
        "it spares him no more"
    );
    assert_eq!(harm::shown(harness.world()).as_deref(), Some("The maw"));
    tungsten::core::physics::teleport(harness.world_mut(), sexton, here);
    if harness.world().is_alive(starveling) {
        harness.world_mut().despawn(starveling);
    }
    harness.step(240);
    mend(&mut harness);

    // The rising: the strangers it is called on, for a while and no longer;
    // one of the town's stays.
    set_full(&mut harness);
    let body = foe(&mut harness, "remains", Vec2::new(40.0, 0.0));
    let known = foe(&mut harness, "remains", Vec2::new(20.0, 0.0));
    let tags = harness
        .world_mut()
        .get_mut::<Tags>(known)
        .expect("its tags");
    let _ = tags.insert("remains.known");
    harness.step(2);
    use_it(
        &mut harness,
        &mut watch,
        "rising",
        here + Vec2::new(30.0, 0.0),
    );
    harness.step(12);
    assert!(!harness.world().is_alive(body) && tagged(&harness, known, "remains"));
    let risen = thrall(&harness).expect("it is up");
    let starveling = foe(&mut harness, "starveling", Vec2::new(110.0, 0.0));
    step_until(&mut harness, 600, "the thrall's blow", |harness| {
        left(harness, starveling) < 3.0
    });
    if harness.world().is_alive(starveling) {
        harness.world_mut().despawn(starveling);
    }
    mend(&mut harness);
    step_until(&mut harness, 21 * 60, "it falls", |harness| {
        !harness.world().is_alive(risen)
    });
    assert!(tagged(&harness, known, "remains"));

    // The veil: a starveling that sees him loses him, and finds him again.
    set_full(&mut harness);
    let starveling = foe(&mut harness, "starveling", Vec2::new(150.0, 0.0));
    let sees = |harness: &UiHarness| {
        let sight = harness.world().get::<Perception>(starveling);
        sight.is_some_and(|sight| sight.sees(sexton))
    };
    step_until(&mut harness, 40, "its sight of him", sees);
    use_it(&mut harness, &mut watch, "veil", here);
    step_until(&mut harness, 20, "it loses him", |harness| !sees(harness));
}
