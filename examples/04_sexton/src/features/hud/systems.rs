//! What moves a stat of the sim's, in the parish's words: [`source_word`],
//! which the annals word an event's causes by.

use tungsten::core::{DataRegistry, Entity, World};
use tungsten::kit::{Effects, Inventory, ItemBase};

use crate::features::parish::HudWords;

/// The word for the `source` of a line on `holder`'s input `stat`: an
/// effect's by its ID, a line the stat declares as `line:<stat>`, any
/// other by its source.
#[must_use]
pub fn source_word(
    world: &World,
    holder: Entity,
    stat: &str,
    source: &str,
    words: &HudWords,
) -> String {
    let serial = source.strip_prefix("effect#").and_then(|rest| {
        let digits = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        rest[..digits].parse::<u64>().ok()
    });
    let effect = serial.and_then(|serial| {
        let effects = world.get::<Effects>(holder)?;
        let mut instances = effects.instances();
        let instance = instances.find(|instance| instance.serial() == serial)?;
        instance.effect().id().map(str::to_owned)
    });
    let worn = serial.and_then(|serial| {
        let mut slots = world.get::<Inventory>(holder)?.slots();
        let (_, slot) = slots.find(|(_, slot)| slot.status() == Some(serial))?;
        let base = world
            .get_resource::<DataRegistry>()?
            .get::<ItemBase>(slot.item()?.base())?;
        Some(base.name().to_lowercase())
    });
    if let Some(worn) = worn {
        return worn;
    }
    let name = match effect {
        Some(id) => id,
        None if source == "stat" => format!("line:{stat}"),
        None => source.to_owned(),
    };
    words.word(&name).to_owned()
}
