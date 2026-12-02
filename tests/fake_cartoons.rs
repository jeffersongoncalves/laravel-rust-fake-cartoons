use std::collections::HashSet;

use laravel_rust_fake_cartoons::{CARTOON_COMPANIES, CartoonFaker};

#[test]
fn names_are_unique_and_non_empty() {
    let unique: HashSet<_> = CARTOON_COMPANIES.iter().collect();
    assert_eq!(unique.len(), CARTOON_COMPANIES.len());
    assert!(CARTOON_COMPANIES.iter().all(|name| !name.trim().is_empty()));
    assert!(CARTOON_COMPANIES.contains(&"Planet Express"));
}

#[test]
fn faker_gets_the_method() {
    // Compile-time check: the factory Faker implements the extension trait.
    fn assert_impl<T: CartoonFaker>() {}
    assert_impl::<laravel::model::Faker>();
}
