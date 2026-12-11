# salakbali-laravel-rust

Package Laravel for Rust untuk kontak dan jenis kontak pada backend kafe `kedondongmasam`.

- Crate: `salakbali-laravel`
- Provider: `SalakBaliServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Test

```sh
cargo test -p salakbali-laravel --all-targets --features sqlite
cargo clippy -p salakbali-laravel --all-targets --features sqlite -- -D warnings
```
