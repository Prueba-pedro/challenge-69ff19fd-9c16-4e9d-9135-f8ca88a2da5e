use actix_web::{web, App, HttpServer};
use dotenv::dotenv;
use std::env;

mod models;
mod handlers;
mod routes;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    std::env::set_var("DATABASE_URL", database_url);

    HttpServer::new(|| {
        App::new()
           .configure(routes::user_routes)
    })
   .bind("127.0.0.1:8080")?
   .run()
   .await
}