use actix_web::{web, HttpResponse, Error};
use diesel::prelude::*;
use crate::models::NewUser;

pub async fn create_user(data: web::Json<NewUser>, conn: web::Data<PgConnection>) -> Result<HttpResponse, Error> {
    use crate::schema::users;

    diesel::insert_into(users::table)
       .values(&data.into_inner())
       .execute(&*conn)?
       .map(|_| HttpResponse::Ok().finish())
}