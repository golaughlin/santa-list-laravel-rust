use std::sync::LazyLock;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Country {
    pub name: String,
    pub regions: Vec<String>,
}

impl Country {
    pub fn has_region(&self, region: &str) -> bool {
        self.regions.iter().any(|name| name == region)
    }
}

static COUNTRIES: LazyLock<Vec<Country>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../resources/data/countries.json"))
        .expect("resources/data/countries.json is valid")
});

pub fn all() -> &'static [Country] {
    &COUNTRIES
}

pub fn find(name: &str) -> Option<&'static Country> {
    all().iter().find(|country| country.name == name)
}
