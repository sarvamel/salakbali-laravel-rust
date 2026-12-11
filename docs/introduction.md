# salakbali-laravel

`salakbali-laravel` menyediakan contacts and contact kinds untuk aplikasi Laravel for Rust.

Provider `SalakBaliServiceProvider` mendaftarkan migrasi package. Daftarkan provider
di aplikasi:

```rust
use laravel::Application;
use salakbali_laravel::SalakBaliServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SalakBaliServiceProvider);
    })
    .create();
```
