![Laravel Rust Fake Cartoons](banners/laravel-rust-fake-cartoons.png)

# Laravel Rust Fake Cartoons

Cartoon company names for [Laravel for Rust](https://laravel.com/rust) model factories. It adds `fake.cartoon_company()` to the factory `Faker`, which returns names like Planet Express, Krusty Krab, ACME Corporation or Stark Industries.

Rust port of [jeffersongoncalves/laravel-fake-cartoons](https://github.com/jeffersongoncalves/laravel-fake-cartoons).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dev-dependencies]
laravel-rust-fake-cartoons = { git = "https://github.com/jeffersongoncalves/laravel-rust-fake-cartoons" }
```

The crate enables `laravel-rust`'s `database-sqlite` feature, because the factory `Faker` lives behind the database feature.

## Usage

```rust
use laravel::model::{Faker, IntoCreate, create, factory};
use laravel_rust_fake_cartoons::CartoonFaker;

#[factory(Company)]
pub struct CompanyFactory;

impl CompanyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Company> {
        create!(Company { name: fake.cartoon_company().to_owned() })
    }
}
```

`CARTOON_COMPANIES` holds the full list. Values follow the factory's seed, so seeded tests stay repeatable.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
