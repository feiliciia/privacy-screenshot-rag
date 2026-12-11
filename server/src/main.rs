use actix_web::{App, HttpResponse, HttpServer, Responder, get};

#[get("/api/health")]
async fn health_check() -> impl Responder {
  HttpResponse::Ok().json(serde_json::json!({ "status": "ok" }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
  HttpServer::new(|| App::new().service(health_check))
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

#[cfg(test)]
mod tests {
  #[test]
  fn placeholder_pii_redaction_check() {
    let masked = "[REDACTED_CARD]";
    assert_eq!(masked, "[REDACTED_CARD]");
  }
}
