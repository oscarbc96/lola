//! Linking devices: codes of one use that are typed or scanned.

use domain::{Role, Timestamp};
use protocol::Secret;
use qrcode::{EcLevel, QrCode, render::unicode::Dense1x2, types::QrError};
use rusqlite::{OptionalExtension, Transaction, params};

use crate::{
    Error,
    secrets::{digest, random},
    store::state::{from_key, key},
};

/// How long a code is good, in milliseconds.
const LIFE: i64 = 10 * 60 * 1_000;

/// Wrong codes in a row that void it.
const ATTEMPTS: u32 = 5;

/// A new code and until when it is good. Only its digest is kept.
pub(crate) fn create(
    tx: &Transaction<'_>,
    role: Role,
    now: Timestamp,
) -> Result<(Secret, Timestamp), Error> {
    forget_dead(tx, now)?;
    let code = format!("{:08}", u64::from_be_bytes(random()?) % 100_000_000);
    let expires_at = Timestamp(now.0.saturating_add(LIFE));
    tx.execute(
        "INSERT OR REPLACE INTO pairing_codes (digest, role, expires_at) VALUES (?1, ?2, ?3)",
        params![digest(code.as_bytes()), key(&role)?, expires_at.0],
    )?;
    Ok((Secret::new(code), expires_at))
}

/// Uses a code up and gives the role it is for. A wrong one counts against
/// every code still good: nobody knows which one it was meant to be. The
/// transaction has to be committed either way.
pub(crate) fn redeem(
    tx: &Transaction<'_>,
    code: &Secret,
    now: Timestamp,
) -> Result<Option<Role>, Error> {
    forget_dead(tx, now)?;
    let role: Option<String> = tx
        .query_row(
            "DELETE FROM pairing_codes WHERE digest = ?1 RETURNING role",
            [digest(code.expose().as_bytes())],
            |row| row.get(0),
        )
        .optional()?;
    let count = if role.is_some() {
        "UPDATE pairing_codes SET wrong = 0"
    } else {
        "UPDATE pairing_codes SET wrong = wrong + 1"
    };
    tx.execute(count, [])?;
    role.map(from_key).transpose()
}

fn forget_dead(tx: &Transaction<'_>, now: Timestamp) -> Result<(), Error> {
    tx.execute(
        "DELETE FROM pairing_codes WHERE expires_at <= ?1 OR wrong >= ?2",
        params![now.0, ATTEMPTS],
    )?;
    Ok(())
}

/// The QR, to print in a terminal: black on white whatever its colours are.
pub fn terminal_qr(text: &str) -> Result<String, QrError> {
    let qr = QrCode::with_error_correction_level(text, EcLevel::L)?
        .render::<Dense1x2>()
        .build();
    Ok(qr
        .lines()
        .map(|line| format!("\x1b[30;107m{line}\x1b[0m\n"))
        .collect())
}
