use actix_web::{App, HttpResponse, HttpServer, Responder, get, post};

#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello world!")
}

#[post("/echo")]
async fn echo(req_body: String) -> impl Responder {
    HttpResponse::Ok().body(req_body)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv::dotenv().ok();
    env_logger::init();
    log::info!("Starting server");
    let server = HttpServer::new(|| App::new().service(hello).service(echo))
        .bind(("0.0.0.0", 8080))?
        .run();

    let shutdown_signal = async {
        tokio::signal::ctrl_c().await.unwrap();
        log::warn!("Ctrl-C signal received");
    };

    tokio::select! {
        _ = server => {
            log::info!("Server stopped");
        }
        _ = shutdown_signal => {
            log::info!("Starting graceful shutdown");
        }
    }

    Ok(())
}
