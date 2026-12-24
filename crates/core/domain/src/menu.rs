//! The price of a daily menu, spec section 7 "Menú del dia".

use crate::{ArticleId, Cents, DailyMenu, MenuCourse, MenuPrices};

/// One dish a person chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuPick {
    pub article: ArticleId,
}

/// What one person's menu costs. Dishes that are not on the menu cost nothing.
pub fn menu_price(menu: &DailyMenu, picks: &[MenuPick]) -> Cents {
    let dishes = picks
        .iter()
        .filter_map(|pick| menu.dishes.iter().find(|dish| dish.article == pick.article))
        .map(|dish| (dish.course, dish.supplement));
    price(menu.prices(), dishes)
}

/// Starters and mains set the price: one is half a menu, two the whole one and
/// each one more adds the extra dish. Desserts and drinks are included.
/// Supplements always count. Two dishes never cost less than one.
pub(crate) fn price(
    prices: MenuPrices,
    dishes: impl Iterator<Item = (MenuCourse, Cents)>,
) -> Cents {
    let (mut all, mut counted, mut supplements) = (0, 0_i64, 0_i64);
    for (course, supplement) in dishes {
        all += 1;
        counted += i64::from(matches!(course, MenuCourse::Starter | MenuCourse::Main));
        supplements = supplements.saturating_add(supplement.0);
    }
    let base = match (all, counted) {
        (0, _) => 0,
        (_, 0 | 1) => prices.half.0,
        _ => prices
            .full
            .max(prices.half)
            .0
            .saturating_add(prices.extra_dish.0.saturating_mul(counted - 2)),
    };
    Cents(base.saturating_add(supplements))
}
