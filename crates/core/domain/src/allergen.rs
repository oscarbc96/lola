//! What an article holds and what clashes with a table, spec section 7
//! "Al·lèrgens". Missing data is never shown as safe.

use std::collections::BTreeMap;

use crate::{Allergen, Article, ComponentId, Presence, Variation};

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

/// The allergens of an article without the `removed` components and with its
/// `choices`, by the name of the option. The ones added by hand stay, and what
/// an option brings stays whatever is removed.
pub fn allergens(article: &Article, choices: &[String], removed: &[ComponentId]) -> AllergenInfo {
    let options = || article.variations.iter().flat_map(|v| &v.options);
    // An option that was renamed or deleted since says nothing of what it holds.
    let gone = |choice: &String| options().all(|option| option.name != *choice);
    if !article.reviewed || choices.iter().any(gone) {
        return AllergenInfo::Unknown;
    }
    let kept = article
        .components
        .iter()
        .filter(|component| !removed.contains(&component.id))
        .map(|component| &component.allergens);
    // Two options with the same name count both.
    let chosen = options()
        .filter(|option| choices.contains(&option.name))
        .map(|option| &option.allergens);
    AllergenInfo::Known(merged(&article.added_allergens, kept.chain(chosen)))
}

/// What the options still to choose may bring. Before any choice (`None`) every
/// option counts; once ordered, only those of a required choice nobody made.
pub fn options_may_hold(
    article: &Article,
    choices: Option<&[String]>,
) -> BTreeMap<Allergen, Presence> {
    let mut open: Vec<&Variation> = article.variations.iter().collect();
    if let Some(choices) = choices {
        leave_open(&mut open, choices);
    }
    let held = open
        .into_iter()
        .flat_map(|variation| &variation.options)
        .map(|option| &option.allergens);
    merged(&BTreeMap::new(), held)
}

/// Leaves the required variations that may still be without a choice. A choice
/// says the name of an option, not of which variation: when more variations have
/// that name than times it was chosen, all of them count as open.
fn leave_open(open: &mut Vec<&Variation>, choices: &[String]) {
    fn has(variation: &Variation, name: &str) -> bool {
        variation.options.iter().any(|option| option.name == name)
    }
    let mut left: Vec<&str> = choices.iter().map(String::as_str).collect();
    // One answered variation can tell which one the next name was for.
    loop {
        let sure = left.iter().copied().find(|&name| {
            let times = left.iter().filter(|&&other| other == name).count();
            open.iter().filter(|variation| has(variation, name)).count() <= times
        });
        let Some(name) = sure else { break };
        open.retain(|variation| !has(variation, name));
        left.retain(|&other| other != name);
    }
    open.retain(|variation| variation.required);
}

/// What is added by hand joined with what the parts hold, the most of each.
pub fn merged<'a>(
    added: &BTreeMap<Allergen, Presence>,
    parts: impl IntoIterator<Item = &'a BTreeMap<Allergen, Presence>>,
) -> BTreeMap<Allergen, Presence> {
    let mut found = added.clone();
    for (&allergen, &presence) in parts.into_iter().flatten() {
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
