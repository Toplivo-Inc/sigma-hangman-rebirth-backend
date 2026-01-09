use actix_web::{App, HttpResponse, HttpServer, Responder, get, post};
use dotenvy::dotenv;

#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello world!")
}

#[post("/echo")]
async fn echo(req_body: String) -> impl Responder {
    HttpResponse::Ok().body(req_body)
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init();

    log::info!("Starting server");

    HttpServer::new(|| App::new().service(hello).service(echo))
        .bind(("0.0.0.0", 8080))?
        .run()
        .await
}
