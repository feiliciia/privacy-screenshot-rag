use actix_cors::Cors;
use actix_web::{App, HttpResponse, HttpServer, Responder, get};

//check endpoint used by the client to verify backend connectivity
#[get("/api/health")]
async fn health_check() -> impl Responder {
  HttpResponse::Ok().json(serde_json::json!({ "status": "ok" }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
  HttpServer::new(|| {
    App::new()
      //allows requests from the vite dev server and capacitor webview
      .wrap(Cors::permissive())
      .service(health_check)
  })
  .bind(("127.0.0.1", 8080))?
  .run()
  .await
}

#[cfg(test)]
mod tests {
  use super::*;
  use actix_web::{App, test};

  //verifies that /api/health returns {"status": "ok"} as should
  #[actix_web::test]
  async fn test_health_check_returns_ok() {
    let app = test::init_service(App::new().service(health_check)).await;
    let req = test::TestRequest::get().uri("/api/health").to_request();
    let body: serde_json::Value = test::call_and_read_body_json(&app, req).await;

    assert_eq!(body, serde_json::json!({ "status": "ok" }));
  }
}
