mod app;
mod models;
mod routes;
use tracing::info;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    // Intialise tracing
    tracing_subscriber::fmt::init();

    // Create the app router
    let app = app::build_router().await;

    // Initialise the listener
    let listener = tokio::net::TcpListener::bind("0.0.0.0:5000").await.unwrap();

    // Start the application
    info!("Server started on http://0.0.0.0:5000/");
    axum::serve(listener, app).await.unwrap();
}
