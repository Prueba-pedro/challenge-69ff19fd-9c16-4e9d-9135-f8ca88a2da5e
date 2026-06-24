#[cfg(test)]
mod tests {
    use actix_web::{test, App};
    use diesel::prelude::*;
    use crate::models::NewUser;

    #[actix_rt::test]
    async fn test_create_user() {
        let app = test::init_service(App::new().route("/", web::post().to(create_user))).await;
        let req = test::TestRequest::post()
           .uri("/")
           .set_json(&NewUser { name: "John Doe".to_string(), email: "john@example.com".to_string(), role: "user".to_string() })
           .to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
    }
}