# Evidence

Scope: coverage, claims, drift, and probes behind the `salakbali-laravel` docs and skill.
Version: `0.1.1` (`8f11d8c`), analyzed `2026-12-14`.

## 1. Coverage ledger

| Path | Lines | Role | Read | Evidence use |
| --- | --- | --- | --- | --- |
| `src/lib.rs` | 45 | public entry | full | module list, re-exports, doctest |
| `src/error.rs` | 56 | public source | full | variants, messages, framework bridge |
| `src/events.rs` | 17 | public source | full | both events |
| `src/integration.rs` | 60 | public source | full | typed ID, trait, column fragment |
| `src/provider.rs` | 15 | public source | full | migration registration |
| `src/models/mod.rs` | 3 | module | full | re-export |
| `src/models/contact.rs` | 55 | public source | full | kind, model, labels |
| `src/services/mod.rs` | 1 | module | full | module path |
| `src/services/contacts/mod.rs` | 19 | public source | full | `Contacts` |
| `src/services/contacts/create.rs` | 54 | public source | full | create flow, duplicate check, event |
| `src/services/contacts/update.rs` | 83 | public source | full | partial update, duplicate check |
| `src/services/contacts/find.rs` | 11 | public source | full | find |
| `src/services/contacts/by_kind.rs` | 22 | public source | full | listing and order |
| `src/services/contacts/deactivate.rs` | 26 | public source | full | deactivate and event |
| `src/services/contacts/integration.rs` | 35 | public source | full | typed-ID helpers |
| `src/support/contact_query.rs` | 27 | public source | full | filters |
| `src/support/mod.rs` | 66 | public source | full | normalization |
| `src/support/new_contact.rs` | 74 | public source | full | create input |
| `src/support/update_contact.rs` | 76 | public source | full | update input |
| `tests/common/mod.rs` | 37 | test support | full | driver switch |
| `tests/contacts.rs` | 128 | test | full | service behavior |
| `tests/integration.rs` | 70 | test | full | consumer contract |
| `database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs` | 22 | schema | full | columns and indexes |
| `playground/src/app.rs` | 38 | example app | full | provider wiring, smoke test |
| `playground/src/main.rs` | 9 | example app | full | entry point |
| `build.rs` | 7 | build script | full | rerun paths |
| `Cargo.toml` | 64 | manifest | full | version, MSRV, features, dependencies |
| `CHANGELOG.md` | 12 | release notes | full | drift check |
| `justfile` | 76 | task runner | full | local equivalents of CI commands |
| `.github/workflows/ci.yml` | 164 | CI | full | jobs and database URLs |
| `README.md` | 338 | docs | full | audit input |
| `docs/*.md` | 796 | docs | full | written in this pass |
| `.opencode/skills/salakbali-laravel/**` | 809 | skill | full | written in this pass |

Summary: 25 tracked source and test files, 1049 lines in `src/`, `tests/`, `database/`, and
`playground/src/`, all read in full. Generated and unrelated files (`Cargo.lock`,
`.github/ISSUE_TEMPLATE/`, `docker/`, `LICENSE.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`,
`SECURITY.md`) were not used as evidence.

## 2. Evidence table

| ID | Claim | Source | Anchor | Confidence | Notes |
| --- | --- | --- | --- | --- | --- |
| E-001 | One table holds customers, suppliers, and staff. | schema | `database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:4-22` | CONFIRMED | no other table or migration |
| E-002 | `ContactKind` has three variants and stores lowercase labels. | public source | `src/models/contact.rs:6-27` | CONFIRMED | `as_str` maps each variant |
| E-003 | `Contact` has eleven public fields including both timestamps. | public source | `src/models/contact.rs:29-55` | CONFIRMED | `active` has `#[default]` |
| E-004 | Email is unique per kind, not globally. | schema + test | `database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:18`, `tests/contacts.rs:31-49` | CONFIRMED | probe P-001 |
| E-005 | Email is trimmed and lowercased before storage. | public source + test | `src/support/mod.rs:19-46`, `tests/contacts.rs:13-29` | CONFIRMED | stored `ayu@example.com` |
| E-006 | An empty email becomes `None`. | public source | `src/support/mod.rs:24-27` | CONFIRMED | same for the other text fields |
| E-007 | The email shape check rejects a missing `@`, empty parts, too many `@`, a domain without a dot, and leading, trailing, or doubled dots. | public source + test | `src/support/mod.rs:29-45`, `tests/contacts.rs:51-61` | CONFIRMED | `not-an-email` covered |
| E-008 | Text fields are capped at 255 bytes. | public source | `src/support/mod.rs:13`, `src/support/mod.rs:29`, `src/support/mod.rs:58-63` | CONFIRMED | `TooLong` carries the field name |
| E-009 | `create` checks the email pair, inserts, and dispatches `ContactCreated`. | public source | `src/services/contacts/create.rs:14-53` | CONFIRMED | event after the insert |
| E-010 | `update` returns `NotFound` for an unknown ID and never writes `kind`. | public source | `src/services/contacts/update.rs:11-82` | CONFIRMED | `UpdateContact` has no `kind` |
| E-011 | `update` excludes the current row from the duplicate check. | public source | `src/services/contacts/update.rs:46-60` | CONFIRMED | `Contact::id.ne(contact.id)` |
| E-012 | `find` returns `Ok(None)` when the row is missing. | public source | `src/services/contacts/find.rs:8-10` | CONFIRMED | no `NotFound` |
| E-013 | `by_kind` filters kind, optional active, optional limit, and orders by `display_name`. | public source + test | `src/services/contacts/by_kind.rs:9-21`, `tests/contacts.rs:91-113` | CONFIRMED | Ayu before Zaki |
| E-014 | `deactivate` sets `active = false`, keeps the row, and dispatches `ContactArchived`. | public source + test | `src/services/contacts/deactivate.rs:9-25`, `tests/contacts.rs:115-128` | CONFIRMED | no delete path exists |
| E-015 | `ContactId`, `HasContact`, and `contact_column` form the consumer surface with no foreign key. | public source + test | `src/integration.rs:14-60`, `tests/integration.rs:24-48` | CONFIRMED | consumer defined in the test |
| E-016 | `by_ids` returns an empty vector for an empty slice and orders by `display_name`. | public source + test | `src/services/contacts/integration.rs:21-34`, `tests/integration.rs:50-70` | CONFIRMED | |
| E-017 | The provider registers `database/migrations` and calls `discover`. | public source | `src/provider.rs:4-14` | CONFIRMED | single migration |
| E-018 | `SalakError` has six variants and no `PartialEq`. | public source | `src/error.rs:6-43` | CONFIRMED | `thiserror::Error` derive |
| E-019 | Every public table row maps to `0.1.0` in the changelog. | changelog | `CHANGELOG.md:7-12` | WEAK | one release entry lists types, not methods |
| E-020 | The integration surface is absent from the changelog entry. | changelog | `CHANGELOG.md:12` | CONFIRMED | named types differ from `src/lib.rs:39-45` |

Every public claim in `README.md`, `docs/`, and the skill maps to a row above. E-019 is WEAK
because no per-method history exists; the docs label the `Since` column accordingly.

## 3. Drift table

| ID | Version | Documented | Observed | Guidance |
| --- | --- | --- | --- | --- |
| D-001 | `0.1.1` | `CHANGELOG.md` ends at `0.1.0` | `Cargo.toml:3` declares `0.1.1` | Treat the source at `8f11d8c` as the `0.1.1` contract; the drift is stated in README and `docs/compatibility.md`. |
| D-002 | `0.1.1` | No release tag for `0.1.1` in the checked-out history | `git log -1` is the merge commit `8f11d8c` | Cite the commit, not a tag, in every page header. |
| D-003 | `0.1.1` | Changelog names six types | `src/lib.rs:39-45` re-exports sixteen items, including the integration surface and events | Treat the changelog as a partial summary; `docs/compatibility.md` lists the omission. |
| D-004 | `0.1.1` | `address` is a `text` column | `normalize_text` rejects over 255 bytes | Document the limit as a package rule, not a column constraint. |

## 4. Probe log

| ID | Command | Working directory | Runtime | Exit | Output | Date |
| --- | --- | --- | --- | --- | --- | --- |
| P-001 | `cargo test -p salakbali-laravel --all-targets --features sqlite` | `/root/project/salakbali-laravel-rust` | rustc 1.100.1 | 0 | 6 contact tests passed, 2 integration tests passed | 2026-12-14 |
| P-002 | `cargo test -p salakbali-laravel --doc --features sqlite` | `/root/project/salakbali-laravel-rust` | rustc 1.100.1 | 0 | 2 doctests passed (`src/lib.rs:7`, `src/lib.rs:18`) | 2026-12-14 |

No PostgreSQL or MySQL probe was run: both need Docker services. The CI workflow defines those
jobs (`.github/workflows/ci.yml:55-121`), and this document does not claim a local pass for them.

## 5. Decision log

| Decision | Why | Alternative rejected |
| --- | --- | --- |
| Pin `0.1.1` at commit `8f11d8c` | Manifest version and checked-out HEAD agree; no `0.1.1` tag exists | Claiming a version range without a probe |
| Document the unique index and the service check as two layers | The check returns a typed error; the index is the concurrency guard | Presenting the check as sufficient under concurrent writes |
| Document the changelog gap | `CHANGELOG.md:12` omits the integration surface and events | Pretending the changelog is complete |
| Describe empty string as the clear path for `tax_id`, `address`, `external_ref` | Those fields have no `clear_*` builder, and `normalize_text` maps `""` to `None` | Inventing builders that do not exist |
| Record no PostgreSQL/MySQL probe | No Docker service was started in this pass | Copying CI status as a local result |
