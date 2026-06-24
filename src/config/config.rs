use dotenv::dotenv;
use std::env;

pub fn init_config() {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    std::env::set_var("DATABASE_URL", database_url);
}