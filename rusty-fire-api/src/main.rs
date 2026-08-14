use std::env;

use axum::{
    Router,
    extract::{Json, State},
    http::{StatusCode, header},
    response::Response,
    routing::post,
};
use serde::Deserialize;

use std::sync::Arc;
use tokio::sync::Semaphore;

#[derive(Clone)]
struct AppState {
    semaphore: Arc<Semaphore>,
}

#[derive(Deserialize)]
struct GenerateRequest {
    max_x: u32,
    max_y: u32,
    functions: u32,
    iterations: u64,
}

#[tokio::main]
async fn main() {
    let max_gen_str = env::var("MAX_GEN").unwrap_or(String::from("4"));
    let max_gen: usize = max_gen_str.parse().unwrap();
    let state = AppState {
        semaphore: Arc::new(Semaphore::new(max_gen)),
    };
    let app = Router::new()
        .route("/generate", post(generate))
        .with_state(state);
    let host = env::var("HOST").unwrap_or(String::from("0.0.0.0"));
    let port = env::var("PORT").unwrap_or(String::from("3000"));
    let bind_addr = format!("{}:{}", host, port);
    let listener = tokio::net::TcpListener::bind(bind_addr).await.unwrap();

    axum::serve(listener, app).await.unwrap();
}

async fn generate(
    State(state): State<AppState>,
    Json(params): Json<GenerateRequest>,
) -> Result<Response, StatusCode> {
    let _permit = state
        .semaphore
        .acquire()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let output = std::env::temp_dir().join(format!("{}.png", uuid::Uuid::new_v4()));

    let output_for_generator = output.clone();

    tokio::task::spawn_blocking(move || {
        rusty_fire::generate_flame(
            params.max_x,
            params.max_y,
            output_for_generator.to_string_lossy().into_owned(),
            params.iterations,
            params.functions,
        )
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let image = tokio::fs::read(&output)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let _ = tokio::fs::remove_file(&output).await;

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/png")
        .header(
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"result.png\"",
        )
        .body(image.into())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
