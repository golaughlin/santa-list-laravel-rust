use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{children, toys};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/children");

    resource!(children);
    resource!(children::presents::{store, destroy}).shallow();
    resource!(toys::{index, store, show, update, destroy});

    route.fallback(async || laravel::abort(404));
}
