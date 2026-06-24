use actix_web::{web, HttpResponse, Error};
use diesel::prelude::*;
use crate::models::User;

pub async fn update_user(id: web::Path<i32>, data: web::Json<User>, conn: web::Data<PgConnection>) -> Result<HttpResponse, Error> {
    use crate::schema::users;

    diesel::update(users::table.find(id.into_inner()))
       .set(&data.into_inner())
       .execute(&*conn)?
       .map(|_| HttpResponse::Ok().finish())
}