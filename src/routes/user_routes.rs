use actix_web::{web, Scope};
use crate::handlers::{create_user, get_user, update_user, delete_user};

pub fn user_routes(cfg: &mut web::ServiceConfig) {
    let scope = web::scope("/users")
       .route("/", web::post().to(create_user))
       .route("/{id}", web::get().to(get_user))
       .route("/{id}", web::put().to(update_user))
       .route("/{id}", web::delete().to(delete_user));
    cfg.service(scope);
}