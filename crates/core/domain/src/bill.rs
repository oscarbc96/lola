//! What a sitting owes, spec section 8. Whole cents only.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    Cents, ItemShare, Rejection, Sitting, SittingId, Split, State, Unit, UnitId, UnitState, menu,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bill {
    /// Every unit that is not cancelled, one line each. The dishes of a menu
    /// share theirs.
    pub lines: Vec<BillLine>,
    /// The priced lines.
    pub total: Cents,
    pub paid: Cents,
    /// Never negative.
    pub due: Cents,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BillLine {
    /// What a payment names: for a menu, its group.
    pub unit: UnitId,
    pub name: String,
    /// `None` for a special order still without one: nothing can be charged.
    pub price: Option<Cents>,
    /// How many parts the unit is divided into, 1 while nobody has shared it.
    pub shares: u32,
    pub shares_paid: u32,
    /// What item payments have charged for this unit.
    pub paid: Cents,
}

/// What a payment would charge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Charge {
    pub amount: Cents,
    /// The part of `amount` that goes to each unit; empty for equal parts.
    pub units: Vec<(UnitId, Cents)>,
}

/// An unknown sitting owes nothing.
pub fn bill(state: &State, sitting: SittingId) -> Bill {
    state.sitting(sitting).map(of).unwrap_or_default()
}

pub(crate) fn of(sitting: &Sitting) -> Bill {
    let mut lines = Vec::new();
    let mut menus: BTreeMap<UnitId, Vec<&Unit>> = BTreeMap::new();
    for unit in sitting.units.values() {
        if unit.state == UnitState::Cancelled {
            continue;
        }
        match &unit.menu {
            Some(kept) => menus.entry(kept.group).or_default().push(unit),
            None => lines.push(line(sitting, unit.id, unit.name.clone(), unit.price)),
        }
    }
    for (group, dishes) in menus {
        // All the dishes of a group were sent with the same menu.
        if let Some(kept) = dishes.first().and_then(|dish| dish.menu.as_ref()) {
            let chosen = dishes
                .iter()
                .filter_map(|dish| dish.menu.as_ref())
                .map(|dish| (dish.course, dish.supplement));
            let price = menu::price(kept.prices, chosen);
            lines.push(line(sitting, group, kept.name.clone(), Some(price)));
        }
    }
    lines.sort_by_key(|line| line.unit);
    let total = sum(lines.iter().filter_map(|line| line.price));
    let paid = sum(sitting.payments.values().map(|payment| payment.amount));
    Bill {
        lines,
        total,
        paid,
        due: Cents(total.0.saturating_sub(paid.0)),
    }
}

/// A line with what item payments have charged for it.
fn line(sitting: &Sitting, unit: UnitId, name: String, price: Option<Cents>) -> BillLine {
    let mut line = BillLine {
        unit,
        name,
        price,
        shares: 1,
        shares_paid: 0,
        paid: Cents(0),
    };
    for payment in sitting.payments.values() {
        let Split::Items(items) = &payment.split else {
            continue;
        };
        for item in items.iter().filter(|item| item.unit == unit) {
            line.shares = item.of;
            line.shares_paid = line.shares_paid.saturating_add(item.shares);
        }
        for (_, amount) in payment.units.iter().filter(|(id, _)| *id == unit) {
            line.paid = add(line.paid, *amount);
        }
    }
    line
}

impl Bill {
    /// The first special order that still needs a price.
    pub fn unpriced(&self) -> Option<UnitId> {
        self.lines
            .iter()
            .find(|line| line.price.is_none())
            .map(|line| line.unit)
    }

    /// What is left, in `parts` equal parts: the first of them is what the
    /// next payment charges. Empty when nothing can be charged.
    pub fn equal_parts(&self, parts: u32) -> Vec<Cents> {
        if self.due.0 == 0 || self.unpriced().is_some() {
            return Vec::new();
        }
        let due = self.due.0;
        (0..parts)
            .map(|i| Cents(first_parts(due, parts, i + 1) - first_parts(due, parts, i)))
            .collect()
    }

    /// What a split charges now. Leftover cents go to the first parts, and
    /// never more than what is left to pay.
    pub fn charge(&self, split: &Split) -> Result<Charge, Rejection> {
        if let Some(unit) = self.unpriced() {
            return Err(Rejection::MissingPrice(unit));
        }
        match split {
            Split::Equal { parts: 0 } => Err(Rejection::BadShare),
            _ if self.due.0 == 0 => Err(Rejection::NothingDue),
            Split::Equal { parts } => Ok(Charge {
                amount: Cents(first_parts(self.due.0, *parts, 1)),
                units: Vec::new(),
            }),
            Split::Items(items) => self.charge_items(items),
        }
    }

    fn charge_items(&self, items: &[ItemShare]) -> Result<Charge, Rejection> {
        if items.is_empty() {
            return Err(Rejection::BadShare);
        }
        let mut seen = BTreeSet::new();
        let mut left = self.due.0;
        let mut units = Vec::new();
        for item in items {
            let line = self
                .lines
                .iter()
                .find(|line| line.unit == item.unit)
                .ok_or(Rejection::UnknownUnit)?;
            if !seen.insert(item.unit) || item.shares == 0 || item.of == 0 {
                return Err(Rejection::BadShare);
            }
            if line.shares_paid >= line.shares {
                return Err(Rejection::AlreadyPaid);
            }
            // Once shared, the unit stays divided the same way.
            if line.shares_paid > 0 && item.of != line.shares {
                return Err(Rejection::BadShare);
            }
            let open = item.of - line.shares_paid;
            if item.shares > open {
                return Err(if line.shares_paid > 0 {
                    Rejection::AlreadyPaid
                } else {
                    Rejection::BadShare
                });
            }
            let price = line.price.map_or(0, |price| price.0);
            let owed = price.saturating_sub(line.paid.0).max(0);
            let amount = first_parts(owed, open, item.shares).min(left);
            left -= amount;
            units.push((item.unit, Cents(amount)));
        }
        Ok(Charge {
            amount: Cents(self.due.0 - left),
            units,
        })
    }
}

/// The first `take` of the `parts` equal parts of `amount`.
fn first_parts(amount: i64, parts: u32, take: u32) -> i64 {
    let (parts, take) = (i64::from(parts), i64::from(take));
    amount / parts * take + (amount % parts).min(take)
}

fn add(a: Cents, b: Cents) -> Cents {
    Cents(a.0.saturating_add(b.0))
}

fn sum(amounts: impl Iterator<Item = Cents>) -> Cents {
    amounts.fold(Cents(0), add)
}
