//! What an article holds and what clashes with a table, spec section 7
//! "Al·lèrgens". Missing data is never shown as safe.

use std::collections::BTreeMap;

use crate::{Allergen, Article, ComponentId, Presence};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AllergenInfo {
    /// Nobody has reviewed the article.
    Unknown,
    /// Allergens that are not listed are not there.
    Known(BTreeMap<Allergen, Presence>),
}

/// How an article goes with the allergies of a table, worst last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Clash {
    None,
    Traces,
    Contains,
    Unknown,
}

/// The allergens of an article without the `removed` components. The ones added
/// by hand stay.
pub fn allergens(article: &Article, removed: &[ComponentId]) -> AllergenInfo {
    if !article.reviewed {
        return AllergenInfo::Unknown;
    }
    let kept = article
        .components
        .iter()
        .filter(|component| !removed.contains(&component.id));
    AllergenInfo::Known(merged(
        &article.added_allergens,
        kept.map(|component| &component.allergens),
    ))
}

/// What is added by hand joined with what the components hold, the most of each.
pub fn merged<'a>(
    added: &BTreeMap<Allergen, Presence>,
    components: impl IntoIterator<Item = &'a BTreeMap<Allergen, Presence>>,
) -> BTreeMap<Allergen, Presence> {
    let mut found = added.clone();
    for (&allergen, &presence) in components.into_iter().flatten() {
        let known = found.entry(allergen).or_insert(presence);
        *known = presence.max(*known);
    }
    found
}

/// Unknown stays unknown, even for a table without allergies.
pub fn clash(info: &AllergenInfo, table: &[Allergen]) -> Clash {
    let AllergenInfo::Known(found) = info else {
        return Clash::Unknown;
    };
    table
        .iter()
        .filter_map(|allergen| found.get(allergen))
        .map(|presence| match presence {
            Presence::Traces => Clash::Traces,
            Presence::Contains => Clash::Contains,
        })
        .max()
        .unwrap_or(Clash::None)
}
