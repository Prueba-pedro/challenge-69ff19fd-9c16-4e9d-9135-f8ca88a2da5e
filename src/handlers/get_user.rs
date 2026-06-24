use actix_web::{web, HttpResponse, Error};
use diesel::prelude::*;
use crate::models::User;

pub async fn get_user(id: web::Path<i32>, conn: web::Data<PgConnection>) -> Result<HttpResponse, Error> {
    use crate::schema::users::dsl::*;

    let result = users.find(id.into_inner()).first::<User>(&*conn)?;
    Ok(HttpResponse::Ok().json(result))
}