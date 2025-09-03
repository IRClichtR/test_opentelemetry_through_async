use axum::{Json, Router};
use tokio;
use otel_config::setup_tracing_logger;
use tracing::{info, debug, instrument};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
struct AnswerResponse {
    answer: String,
}

#[instrument(skip_all)]
async fn health_handler() -> &'static str {
    "Locked and loaded: ready for action!"
}

#[instrument(skip_all)]
async fn auth_handler() -> &'static str {
    let _ = tokio::spawn(async move {
        debug!("Processing auth request");
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    });
    debug!("Auth handler completed");
    "Authentication successful"
}

#[instrument(skip_all)]
async fn answer_handler(Json(payload): axum::extract::Json<serde_json::Value>) -> Json<AnswerResponse> {

    debug!("Received payload: {:?}", payload);
    let handler = tokio::spawn(async move {
        debug!("Processing answer request");
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;

        match payload["question"].as_str() {
            Some(q) if q.contains("hello") || q.contains("hi") => "Hello! How can I help you?",
            Some(q) if q.contains("time") => "It's always time for questions!",
            Some(q) if q.contains("weather") => "The weather is perfect for asking questions!",
            _ => "That's an interesting question! I'm still learning.",
        }
    });
    let answer = handler.await.unwrap_or("Failed to process the request");

    Json(AnswerResponse {
        answer: answer.to_string(),
    })
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    setup_tracing_logger("answer_giver")?;

    let span = tracing::info_span!("answer_giver");
    let _enter = span.enter();

    tracing::info!("Processing request...");

    let app = Router::new()
        .route("/health", axum::routing::get(health_handler))
        .route("/auth", axum::routing::post(auth_handler))
        .route("/answer", axum::routing::post(answer_handler));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    info!("Listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;
    Ok(())
}
