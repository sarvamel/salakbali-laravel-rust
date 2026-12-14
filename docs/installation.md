# Installation

This page adds `salakbali-laravel` to a Laravel for Rust application, runs its migration, and
proves the package boots.

Package `salakbali-laravel` `0.1.1`, commit `8f11d8c`, Rust `1.99`.

## Before you start

- Rust `1.99` or newer, edition 2024 (`Cargo.toml:4-5`).
- `laravel-rust` `0.3.0` in the application, with one database driver enabled
  (`Cargo.toml:42`).
- A configured database. The package creates one table and needs no other service.

## Add the dependency

From crates.io:

```toml
[dependencies]
salakbali-laravel = "0.1"
```

From a sibling checkout:

```toml
[dependencies]
salakbali-laravel = { path = "../salakbali-laravel-rust" }
```

Import the crate as `salakbali_laravel` (`Cargo.toml:22-23`). The crate features `sqlite`,
`postgres`, and `mysql` exist so the package can build, test, and publish on its own; the
application chooses its driver on its `laravel-rust` dependency (`Cargo.toml:46-51`).

## Register the provider

```rust
use laravel::Application;
use salakbali_laravel::SalakbaliServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SalakbaliServiceProvider);
    })
    .create();
```

`SalakbaliServiceProvider::register` adds `database/migrations` and calls `discover`
(`src/provider.rs:4-14`). The package has one migration; it creates `salakbali_contacts` with a
unique index on `(kind, email)` and an index on `(kind, active, display_name)`
(`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:4-22`).

The provider is not optional in practice: without it the migration does not run, and every
`Contacts` call fails against a missing table.

## Run migrations

If the application already runs migrations, no extra command is needed. With the bundled
playground:

```sh
cd playground && cargo run -p playground -- migrate
```

The `justfile` wraps the same commands: `just migrate`, `just setup`, and `just serve`
(`justfile:50-57`).

## Verify

Run from the package root:

```sh
cargo test -p salakbali-laravel --all-targets --features sqlite
cargo test -p salakbali-laravel --doc --features sqlite
```

Expected: 6 contact tests, 2 integration tests, and 2 doctests pass. On `0.1.1` at commit
`8f11d8c` the first command reports exactly those counts and the second compiles the two
`no_run` examples in the crate doc.

## If it fails

| Symptom | Cause | Fix |
| --- | --- | --- |
| `no matching package named laravel-rust` | The application has no `laravel-rust` dependency. | Add `laravel-rust = "0.3.0"`. |
| A missing-table error from the first `Contacts` call | The provider is not registered or the migration did not run. | Register `SalakbaliServiceProvider` and run the migration. |
| A driver error at build time | No database feature is enabled on the application's `laravel-rust`. | Enable `database-sqlite`, `database-postgres`, or `database-mysql`. |
| `SalakError::Database` on every write | The `laravel::Error` inside it names the real cause. | Read the wrapped error. |

## Next

Read [Usage](usage.md) for create, list, update, deactivate, and typed-ID recipes.

## Sources

- `Cargo.toml:3-5`, `Cargo.toml:22-23`, `Cargo.toml:42`, `Cargo.toml:46-51` — version,
  runtime, library name, dependency, features.
- `src/provider.rs:1-15` — provider and migration registration.
- `database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:1-22` — schema.
- `justfile:3-20`, `justfile:50-57` — test and playground commands.
