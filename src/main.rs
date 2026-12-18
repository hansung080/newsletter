use std::io;
use actix_web::{web, App, HttpRequest, HttpServer, Responder};

async fn greet(req: HttpRequest) -> impl Responder {
    let name = req.match_info().get("name").unwrap_or("world");
    format!("Hello, {}!", &name)
}

// The reason for using `#[tokio::main]` instead of `#[actix_web::main]` is to take advantage of
// Tokio's work stealing functionality. Work stealing is a mechanism in which an idle worker thread
// in a thread pool takes tasks from another worker thread's task queue and executes them, thereby
// distributing the workload among worker threads.
#[tokio::main]
async fn main() -> io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(greet))
            .route("/{name}", web::get().to(greet))
    })
        .bind("127.0.0.1:8000")?
        .run()
        .await
}
