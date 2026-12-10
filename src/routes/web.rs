use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::children;

pub fn routes(route: &mut Router) {
    route.redirect("/", "/children");

    resource!(children);
    resource!(children::presents::{store, destroy}).shallow();

    route.fallback(async || laravel::abort(404));
}
