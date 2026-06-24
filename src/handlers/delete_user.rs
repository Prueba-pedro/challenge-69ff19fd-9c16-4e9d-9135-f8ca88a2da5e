use actix_web::{web, HttpResponse, Error};
use diesel::prelude::*;

pub async fn delete_user(id: web::Path<i32>, conn: web::Data<PgConnection>) -> Result<HttpResponse, Error> {
    use crate::schema::users::dsl::*;

    diesel::delete(users.find(id.into_inner())).execute(&*conn)?;
    Ok(HttpResponse::Ok().finish())
}