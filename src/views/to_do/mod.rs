use actix_web::web;
mod create;
mod edit;
mod get;
mod utils;
use super::path::Path;

pub fn item_factory(app: &mut web::ServiceConfig) {
    let base_path: Path = Path {
        prefix: String::from("/item"),
    };
    app.route(
        &base_path.define(String::from("/create/{title}")),
        web::post().to(create::create),
    )
    .route(
        &base_path.define(String::from("/get")),
        web::get().to(get::get),
    )
    .route(
        &base_path.define(String::from("/edit")),
        web::put().to(edit::edit),
    );
}
