# AGENTS.md

## Layout

- `crates/core/domain`: types, commands, events and pure rules. No network, disk or clock.
- `crates/core/protocol`: the JSON frames between app and server, and the pairing QR.
- `crates/core/i18n`: locales and Fluent catalogs (`i18n/locales.toml`).
- `crates/core/sqlite`: private files, connection settings, migrations.
- `crates/mobile/ffi`: UniFFI bridge (`lola_ffi`).
- `apps/server`: the `lola-server` program: storage and command processing.
- `apps/android`: Jetpack Compose app.
- `mise-tasks/mobile`: Android build and binding tasks.
- `scripts`: git hook helpers.

## Rules

- The mise tasks are the gate: `mise run lint`, `mise run clippy`, `mise run test`,
  `mise run deny`, `mise run mobile:android-app`.
- Test first: see the test fail, then make it pass.
- Commits are signed and follow Conventional Commits.
- This repository is public. Never commit venue data, wifi passwords, tokens or
  personal data.
- No third-party branding: no names, logos, icons or animations.
