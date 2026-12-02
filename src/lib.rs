//! Cartoon company names for Laravel for Rust model factories: `fake.cartoon_company()`.

use laravel::model::Faker;

/// Every name `cartoon_company` can return.
pub const CARTOON_COMPANIES: [&str; 19] = [
    "ACME Corporation",
    "Planet Express",
    "Krusty Krab",
    "Chum Bucket",
    "Monsters, Inc.",
    "Buy n Large",
    "Springfield Nuclear Power Plant",
    "Kwik-E-Mart",
    "Pizza Planet",
    "Mom's Friendly Robot Company",
    "Al's Toy Barn",
    "Blips and Chitz",
    "Pawtucket Patriot Ale",
    "Slurm",
    "Insuricare",
    "Moe's Tavern",
    "Wayne Enterprises",
    "Stark Industries",
    "Oscorp",
];

/// Adds `cartoon_company()` to the factory [`Faker`].
pub trait CartoonFaker {
    /// A random fictional company, such as `Planet Express`.
    fn cartoon_company(&mut self) -> &'static str;
}

impl CartoonFaker for Faker {
    fn cartoon_company(&mut self) -> &'static str {
        self.pick(&CARTOON_COMPANIES)
    }
}
