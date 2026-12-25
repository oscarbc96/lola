//! Administration: lists in the order the screens show them.

use std::collections::BTreeMap;

use domain::{
    Allergen, AllergenInfo, Article, ArticleId, DailyMenu, Presence, Staff, Table, allergens,
    merged, options_may_hold,
};
use protocol::DeviceStatus;

use super::Look;

/// By category, then in their place.
pub fn admin_articles(look: &Look) -> Vec<Article> {
    let mut articles: Vec<_> = look.state.articles.values().cloned().collect();
    articles.sort_by(|a, b| (&a.category, a.position, a.id).cmp(&(&b.category, b.position, b.id)));
    articles
}

/// What each reviewed article holds, whatever option is chosen. One nobody reviewed is not there.
pub fn admin_allergens(look: &Look) -> BTreeMap<ArticleId, BTreeMap<Allergen, Presence>> {
    let articles = look.state.articles.values();
    articles
        .filter_map(|article| match allergens(article, &[], &[]) {
            AllergenInfo::Known(found) => {
                let options = options_may_hold(article, None);
                Some((article.id, merged(&found, [&options])))
            }
            AllergenInfo::Unknown => None,
        })
        .collect()
}

/// In their place on the screen.
pub fn admin_tables(look: &Look) -> Vec<Table> {
    let mut tables: Vec<_> = look.state.tables.values().cloned().collect();
    tables.sort_by_key(|table| (table.position, table.id));
    tables
}

/// By name.
pub fn admin_staff(look: &Look) -> Vec<Staff> {
    let mut staff: Vec<_> = look.state.staff.values().cloned().collect();
    staff.sort_by(|a, b| (&a.name, a.id).cmp(&(&b.name, b.id)));
    staff
}

/// By name.
pub fn admin_menus(look: &Look) -> Vec<DailyMenu> {
    let mut menus: Vec<_> = look.state.menus.values().cloned().collect();
    menus.sort_by(|a, b| (&a.name, a.id).cmp(&(&b.name, b.id)));
    menus
}

/// The last list the server gave, by name.
pub fn admin_devices(look: &Look) -> Vec<DeviceStatus> {
    let mut devices = look.session.devices.clone();
    devices.sort_by(|a, b| (&a.name, a.device).cmp(&(&b.name, b.device)));
    devices
}

/// What each daily menu had before its dishes last changed.
pub fn admin_replaced_menus(look: &Look) -> Vec<DailyMenu> {
    look.state.replaced_menus.values().cloned().collect()
}

/// The colour of every category.
pub fn admin_category_colours(look: &Look) -> BTreeMap<String, u8> {
    let colours = super::order::category_colours(look).into_iter();
    colours
        .map(|(name, colour)| (name.to_owned(), colour))
        .collect()
}
