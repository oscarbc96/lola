//! The bridge between the Lola apps and the Rust core, exported with `UniFFI`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use client::views;
use fixed_decimal::Decimal;
use protocol::Secret;

mod actions;
mod linking;
mod records;
mod session;
mod station_records;
mod types;
mod update;
mod view_records;

pub use actions::*;
pub use linking::{KeyVault, LinkedServer, ScannedCode, VaultError};
pub use records::{
    AllergenLevel, Article, Component, DailyMenu, Device, MenuDish, Staff, Table, Variation,
    VariationOption, merged_allergens,
};
pub use session::{BackupView, PairingOffer, RequestError, RequestFailure, SessionView};
pub use station_records::*;
pub use types::*;
pub use update::UpdateDownload;
pub use view_records::*;

use records::{BadId, text, uuid};

uniffi::setup_scaffolding!("lola");

const CATALOG: &str = "i18n";

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum LolaError {
    #[error("storage error: {detail}")]
    Io { detail: String },
    #[error("invalid input: {detail}")]
    InvalidInput { detail: String },
}

/// Why the device could not be linked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error, uniffi::Error)]
pub enum PairingError {
    #[error("not a pairing code")]
    BadCode,
    #[error("another server")]
    WrongServer,
    #[error("no server at that address")]
    Unreachable,
    #[error("refused: {reason:?}")]
    Refused { reason: ErrorCode },
    #[error("the server said something unexpected")]
    Protocol,
    #[error("could not save it")]
    Storage,
}

impl From<client::PairError> for PairingError {
    fn from(value: client::PairError) -> Self {
        use client::PairError as Core;
        match value {
            Core::BadCode => Self::BadCode,
            Core::WrongServer => Self::WrongServer,
            Core::Unreachable => Self::Unreachable,
            Core::Refused(code) => Self::Refused {
                reason: code.into(),
            },
            Core::Protocol => Self::Protocol,
            Core::Storage => Self::Storage,
        }
    }
}

/// Told what changed, from any thread, so the app asks for the view again.
#[uniffi::export(callback_interface)]
pub trait CoreListener: Send + Sync {
    fn on_changed(&self, topic: Topic);
}

struct Relay(Box<dyn CoreListener>);

impl client::Listener for Relay {
    fn on_changed(&self, topic: client::Topic) {
        self.0.on_changed(topic.into());
    }
}

#[derive(uniffi::Record)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub platform: String,
    pub data_dir: String,
}

#[derive(uniffi::Object)]
pub struct LolaCore {
    data_dir: String,
    client: client::Client,
    localizer: Mutex<i18n::Localizer>,
}

/// The messages for `pref`; English when nothing better matches.
fn localizer(pref: &i18n::LocalePref) -> i18n::Localizer {
    let chain = i18n::chain(pref, &[], i18n::LocaleSet::embedded());
    i18n::Localizer::new(chain, &[]).expect("the catalog has an English source")
}

/// An unusable locale means English.
fn locale_pref(code: &str) -> i18n::LocalePref {
    code.replace('_', "-")
        .parse::<i18n::LanguageIdentifier>()
        .map_or(i18n::LocalePref::System, i18n::LocalePref::Code)
}

/// The message `id` in the locale `code`, for the app that could not open its
/// core. An unknown id comes back as is.
#[uniffi::export]
pub fn catalog_text(id: String, code: String) -> String {
    let localizer = localizer(&locale_pref(&code));
    if !localizer.has(CATALOG, &id) {
        return id;
    }
    localizer.format(CATALOG, &id, None).into_owned()
}

impl LolaCore {
    fn open(
        data_dir: String,
        vault: Option<Arc<dyn client::KeyVault>>,
        app_version: Option<String>,
    ) -> Result<Arc<Self>, LolaError> {
        if data_dir.trim().is_empty() {
            return Err(LolaError::InvalidInput {
                detail: "the data directory is empty".into(),
            });
        }
        std::fs::create_dir_all(&data_dir).map_err(|e| LolaError::Io {
            detail: e.to_string(),
        })?;
        let mut options = client::Options {
            vault,
            ..client::Options::default()
        };
        if let Some(app_version) = app_version {
            options.app_version = app_version;
        }
        let client =
            client::Client::open(Path::new(&data_dir), options).map_err(|e| LolaError::Io {
                detail: e.to_string(),
            })?;
        Ok(Arc::new(Self {
            data_dir,
            client,
            localizer: Mutex::new(localizer(&i18n::LocalePref::System)),
        }))
    }

    fn localizer(&self) -> MutexGuard<'_, i18n::Localizer> {
        // A poisoned lock still holds a whole localizer: it is only replaced.
        self.localizer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn message(&self, id: &str) -> String {
        self.localizer().format(CATALOG, id, None).into_owned()
    }

    fn message_with(&self, id: &str, name: &str, value: String) -> String {
        let mut args = i18n::FluentArgs::new();
        args.set(name, value);
        self.localizer()
            .format(CATALOG, id, Some(&args))
            .into_owned()
    }

    fn banner(&self, view: &views::ConnectionView) -> Option<String> {
        // An order that did not get in comes first: someone is waiting for it.
        let refused = view.problems.iter().find(|problem| problem.held);
        if let Some(table) = refused.and_then(|problem| problem.table) {
            let name = self
                .client
                .look(|look| look.state.tables.get(&table).map(|t| t.name.clone()));
            return Some(self.message_with("banner-refused", "name", name.unwrap_or_default()));
        }
        let refused = view
            .problems
            .iter()
            .find(|problem| problem.allergies_refused);
        if let Some(table) = refused.and_then(|problem| problem.table) {
            let name = self
                .client
                .look(|look| look.state.tables.get(&table).map(|t| t.name.clone()));
            return Some(self.message_with(
                "banner-allergies-refused",
                "name",
                name.unwrap_or_default(),
            ));
        }
        let stayed = view
            .problems
            .iter()
            .find_map(|problem| problem.stayed_at.zip(problem.table));
        if let Some((stayed, target)) = stayed {
            let name = |id| {
                self.client
                    .look(|look| look.state.tables.get(&id).map(|t| t.name.clone()))
                    .unwrap_or_default()
            };
            let mut args = i18n::FluentArgs::new();
            args.set("name", name(stayed));
            args.set("to", name(target));
            let localizer = self.localizer();
            let text = localizer.format(CATALOG, "banner-move-refused", Some(&args));
            return Some(text.into_owned());
        }
        let id = match view.link {
            client::LinkState::Unpaired => return None,
            client::LinkState::Connecting | client::LinkState::Offline => "banner-offline",
            client::LinkState::WrongServer => "banner-wrong-server",
            client::LinkState::Unlinked => "banner-unlinked",
            client::LinkState::Online if view.role != Some(domain::Role::Waiter) => return None,
            client::LinkState::Online if !view.kitchen_connected => "banner-kitchen",
            client::LinkState::Online if !view.bar_connected => "banner-bar",
            client::LinkState::Online => return None,
        };
        Some(self.message(id))
    }

    /// What is not on the server yet, in words.
    fn send_label(&self, send: SendState) -> Option<String> {
        let id = match send {
            SendState::Sent => return None,
            SendState::Sending => "table-sending",
            SendState::Unsent => "table-unsent",
        };
        Some(self.message(id))
    }

    fn tile(&self, tile: views::TableTile) -> TableTile {
        let status = match tile.send {
            client::SendState::Unsent => TileStatus::Unsent,
            client::SendState::Sending => TileStatus::Sending,
            client::SendState::Sent if tile.ready > 0 => TileStatus::Ready,
            client::SendState::Sent if tile.draft => TileStatus::Draft,
            client::SendState::Sent if tile.sitting.is_some() => TileStatus::Busy,
            client::SendState::Sent => TileStatus::Free,
        };
        let label = self.message(match status {
            TileStatus::Free => "table-free",
            TileStatus::Busy => "table-busy",
            TileStatus::Draft => "table-draft",
            TileStatus::Ready => "table-ready",
            TileStatus::Sending => "table-sending",
            TileStatus::Unsent => "table-unsent",
        });
        TableTile {
            id: text(tile.id.0),
            name: tile.name,
            kind: tile.kind.into(),
            sitting: tile.sitting.map(|sitting| text(sitting.0)),
            send: tile.send.into(),
            ready: records::count(tile.ready),
            notices: records::count(tile.notices),
            allergies: tile.allergies,
            draft: tile.draft,
            status,
            label,
        }
    }
}

#[uniffi::export]
impl LolaCore {
    /// Open the core on the app's private `data_dir`, creating it if missing.
    #[uniffi::constructor]
    pub fn new(data_dir: String) -> Result<Arc<Self>, LolaError> {
        Self::open(data_dir, None, None)
    }

    /// The same, with the key of the device in `vault` and not in `data_dir`.
    /// `app_version` is that of the installed app, which the server compares
    /// with the one it offers.
    #[uniffi::constructor]
    pub fn with_vault(
        data_dir: String,
        vault: Box<dyn KeyVault>,
        app_version: String,
    ) -> Result<Arc<Self>, LolaError> {
        Self::open(
            data_dir,
            Some(Arc::new(linking::Vault(vault))),
            Some(app_version),
        )
    }

    pub fn app_info(&self) -> AppInfo {
        AppInfo {
            name: "Lola".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            platform: std::env::consts::OS.into(),
            data_dir: self.data_dir.clone(),
        }
    }

    /// Use the locale `code` (`ca`, `es_ES`...); an unusable one means English.
    pub fn set_locale(&self, code: String) {
        *self.localizer() = localizer(&locale_pref(&code));
    }

    /// Format the message `id`. A numeric `count`, `first` or `second` selects
    /// plural forms; every other argument is text, such as a name. An unknown id
    /// comes back as is.
    pub fn localize(&self, id: String, args: HashMap<String, String>) -> String {
        let localizer = self.localizer();
        if !localizer.has(CATALOG, &id) {
            return id;
        }
        let mut fluent = i18n::FluentArgs::new();
        for (name, value) in args {
            match value.parse::<f64>() {
                Ok(number)
                    if matches!(name.as_str(), "count" | "first" | "second")
                        && number.is_finite() =>
                {
                    fluent.set(name, number)
                }
                _ => fluent.set(name, value),
            }
        }
        localizer.format(CATALOG, &id, Some(&fluent)).into_owned()
    }

    /// A new identifier, for what administration creates.
    pub fn new_id(&self) -> String {
        text(client::new_id())
    }

    /// How long ago `at`, in milliseconds since 1970, was: "5 minutes ago".
    pub fn ago(&self, at: i64) -> String {
        let now = jiff::Timestamp::from_millisecond(self.client.server_now().0)
            .unwrap_or_else(|_| jiff::Timestamp::now());
        let then = jiff::Timestamp::from_millisecond(at).unwrap_or(now);
        self.localizer().relative(then, now)
    }

    /// The time of the server now, in milliseconds since 1970: the device
    /// clock corrected by the difference measured at hello.
    pub fn server_now(&self) -> i64 {
        self.client.server_now().0
    }

    /// The id of this device, once linked.
    pub fn device_id(&self) -> Option<String> {
        self.client
            .look(|look| look.session.device.map(|device| text(device.0)))
    }

    /// `cents` of euro as the locale writes it.
    pub fn money(&self, cents: i64) -> String {
        let mut amount = Decimal::from(cents.unsigned_abs());
        amount.multiply_pow10(-2);
        let localizer = self.localizer();
        let mut args = i18n::FluentArgs::new();
        args.set("amount", localizer.number(amount));
        let money = localizer.format(CATALOG, "money", Some(&args));
        let sign = if cents < 0 { "-" } else { "" };
        format!("{sign}{money}")
    }

    /// The cents of a typed price, with a comma or a point; `None` if it is
    /// not a price.
    pub fn parse_money(&self, text: String) -> Option<i64> {
        let text = text.trim().replace(',', ".");
        let (euros, cents) = text.split_once('.').unwrap_or((&text, ""));
        let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
        if euros.is_empty() || cents.len() > 2 || !digits(euros) || !digits(cents) {
            return None;
        }
        let cents: i64 = format!("{cents:0<2}").parse().ok()?;
        euros
            .parse::<i64>()
            .ok()?
            .checked_mul(100)?
            .checked_add(cents)
    }

    /// Links the device with the text of a pairing QR. Waits for the server.
    pub fn pair(&self, qr: String, name: String) -> Result<(), PairingError> {
        Ok(self.client.pair(&qr, &name)?)
    }

    /// Links the device with a typed address and code. Waits for the server.
    pub fn pair_typed(
        &self,
        address: String,
        code: String,
        name: String,
    ) -> Result<(), PairingError> {
        let code = Secret::new(code.trim());
        Ok(self.client.pair_typed(address.trim(), &code, &name)?)
    }

    /// What the text of a pairing QR says, before linking with it.
    pub fn read_qr(&self, qr: String) -> Result<ScannedCode, PairingError> {
        protocol::PairingCode::from_qr(&qr)
            .map(Into::into)
            .map_err(|_| PairingError::BadCode)
    }

    /// The server this device is linked to.
    pub fn server(&self) -> Option<LinkedServer> {
        let (address, fingerprint) = self.client.server()?;
        Some(LinkedServer {
            address,
            fingerprint,
        })
    }

    /// Goes on at `address` if the linked server is there. Waits for it.
    pub fn move_to(&self, address: String) -> Result<(), PairingError> {
        Ok(self.client.move_to(address.trim())?)
    }

    /// Tries to connect now: the device has just got a network.
    pub fn reconnect(&self) {
        self.client.reconnect();
    }

    /// Does what a tap asks. Never waits for the network.
    pub fn act(&self, action: Action) -> ActResult {
        match client::Action::try_from(action) {
            Ok(action) => self.client.act(action).into(),
            Err(BadId) => ActResult::Refused {
                refusal: Refusal::Unknown,
            },
        }
    }

    /// Calls `listener` with every change from now on.
    pub fn subscribe(&self, listener: Box<dyn CoreListener>) {
        self.client.subscribe(Arc::new(Relay(listener)));
    }

    /// The answers of the server to what was asked.
    pub fn session(&self) -> SessionView {
        let session = self.client.look(|look| look.session.clone());
        SessionView {
            answers: session.answers,
            error: session.last_error.map(|error| {
                let error = RequestError::from(error);
                RequestFailure {
                    error,
                    message: self.message(error.message_id()),
                }
            }),
            pairing: session
                .pairing
                .zip(session.pairing_expires)
                .map(|(pairing, expires_at)| PairingOffer {
                    code: pairing.code.expose().to_owned(),
                    expires_at: expires_at.0,
                    qr: pairing.to_qr(),
                    role: pairing.role.into(),
                }),
            wifi: session.wifi,
            backup: session.backup.map(|backup| BackupView {
                last_ok: backup.last_ok.map(|at| at.0),
                failed_at: backup.failed_at.map(|at| at.0),
            }),
        }
    }

    pub fn connection(&self) -> ConnectionView {
        let view = self.client.look(views::connection);
        let banner = self.banner(&view);
        ConnectionView::new(view, banner)
    }

    pub fn tables(&self) -> TablesView {
        let view = self.client.look(views::tables);
        TablesView {
            tables: view
                .tables
                .into_iter()
                .map(|tile| self.tile(tile))
                .collect(),
        }
    }

    /// `None` if there is no such table.
    pub fn table(&self, table: String) -> Option<TableView> {
        let table = domain::TableId(uuid(&table).ok()?);
        let view = self.client.look(|look| views::table(look, table))?;
        let mut view = TableView::new(view, &self.waiter_words());
        view.send_label = self.send_label(view.send);
        let sections = view
            .sections
            .iter_mut()
            .flat_map(|section| &mut section.units);
        for unit in view.now.iter_mut().chain(sections) {
            unit.send_label = self.send_label(unit.send);
        }
        Some(view)
    }

    /// The menu for a table, with what clashes with its allergies.
    pub fn menu(&self, table: String) -> Option<MenuView> {
        let table = domain::TableId(uuid(&table).ok()?);
        let view = self.client.look(|look| views::menu(look, table));
        Some(MenuView::new(view, &self.waiter_words()))
    }

    /// The articles found by what was typed.
    pub fn search(&self, table: String, query: String) -> Vec<ArticleTile> {
        let Ok(table) = uuid(&table).map(domain::TableId) else {
            return Vec::new();
        };
        let list = self.client.look(|look| views::search(look, table, &query));
        list.into_iter()
            .map(|tile| ArticleTile::new(tile, &self.waiter_words()))
            .collect()
    }

    /// The order being written on this device.
    pub fn draft(&self, table: String) -> Option<DraftView> {
        let table = domain::TableId(uuid(&table).ok()?);
        let view = self.client.look(|look| views::draft(look, table));
        Some(DraftView::new(view, &self.waiter_words()))
    }

    /// The order before it is sent, grouped as it will go out.
    pub fn review(&self, table: String) -> Option<ReviewView> {
        let table = domain::TableId(uuid(&table).ok()?);
        let view = self.client.look(|look| views::review(look, table));
        Some(ReviewView::new(view, &self.waiter_words()))
    }

    pub fn bill(&self, sitting: String) -> Option<BillView> {
        let sitting = domain::SittingId(uuid(&sitting).ok()?);
        Some(self.client.look(|look| views::bill(look, sitting)).into())
    }

    /// The equal parts, with `typed` what the people field holds.
    pub fn equal_split(&self, sitting: String, typed: Option<String>) -> Option<EqualSplit> {
        let sitting = domain::SittingId(uuid(&sitting).ok()?);
        let split = self
            .client
            .look(|look| views::equal_split(look, sitting, typed.as_deref()));
        Some(split.into())
    }

    /// What a payment made now would charge, if it can be made.
    pub fn quote(&self, sitting: String, split: Split) -> Option<i64> {
        let sitting = domain::SittingId(uuid(&sitting).ok()?);
        let split = domain::Split::try_from(split).ok()?;
        let amount = self.client.look(|look| views::quote(look, sitting, &split));
        amount.map(|amount| amount.0)
    }

    pub fn serve(&self) -> ServeView {
        self.client.look(views::serve).into()
    }

    pub fn station(&self, station: Station) -> StationView {
        let view = self
            .client
            .look(|look| views::station(look, station.into()));
        self.station_view(view)
    }

    pub fn sold_out(&self) -> SoldOutView {
        let view = self.client.look(views::sold_out);
        self.sold_out_view(view)
    }

    /// What the bar has left to charge.
    pub fn pending(&self) -> PendingView {
        let view = self.client.look(views::pending);
        self.pending_view(view)
    }

    pub fn admin_articles(&self) -> Vec<Article> {
        let list = self.client.look(views::admin_articles);
        list.into_iter().map(Into::into).collect()
    }

    /// What each reviewed article holds, by article id. One nobody reviewed is
    /// not there.
    pub fn admin_allergens(&self) -> HashMap<String, Vec<AllergenLevel>> {
        let found = self.client.look(views::admin_allergens);
        found
            .into_iter()
            .map(|(article, held)| (records::text(article.0), records::levels(&held)))
            .collect()
    }

    pub fn admin_tables(&self) -> Vec<Table> {
        let list = self.client.look(views::admin_tables);
        list.into_iter().map(Into::into).collect()
    }

    /// What each daily menu had before its dishes last changed.
    pub fn admin_replaced_menus(&self) -> Vec<DailyMenu> {
        let list = self.client.look(views::admin_replaced_menus);
        list.into_iter().map(Into::into).collect()
    }

    /// The colour of every category.
    pub fn admin_category_colours(&self) -> HashMap<String, u8> {
        let colours = self.client.look(views::admin_category_colours);
        colours.into_iter().collect()
    }

    /// The next table of a zone, with a number nobody has. `bar` is the name of
    /// the counter.
    pub fn new_table(&self, kind: TableKind, bar: String) -> Table {
        let tables = self.client.look(views::admin_tables);
        let id = domain::TableId(client::new_id());
        domain::new_table(&tables, kind.into(), id, &bar).into()
    }

    pub fn admin_staff(&self) -> Vec<Staff> {
        let list = self.client.look(views::admin_staff);
        list.into_iter().map(Into::into).collect()
    }

    pub fn admin_menus(&self) -> Vec<DailyMenu> {
        let list = self.client.look(views::admin_menus);
        list.into_iter().map(Into::into).collect()
    }

    pub fn admin_devices(&self) -> Vec<Device> {
        let list = self.client.look(views::admin_devices);
        list.into_iter().map(Into::into).collect()
    }
}
