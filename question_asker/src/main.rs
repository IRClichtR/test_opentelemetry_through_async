use otel_config::setup_tracing_logger;
use otel_config::context::ContextCarrier;
use opentelemetry::Context;
use tracing::{instrument, info};
use reqwest::Client;

#[instrument(skip_all)]
async fn try_authenticate_to_answer_giver(client: &Client, api_url: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    info!("Attempting to authenticate to Answer Giver...");

    let response = client
        .post(&format!("{}/auth", api_url))
        .send()
        .await?;

    if response.status().is_success() {
        info!("Successfully authenticated to Answer Giver.");
        Ok(())
    } else {
        info!("Failed to authenticate to Answer Giver.");
        Err("Authentication failed".into())
    }

}

#[instrument(skip_all)]
async fn ask_question(api_url: &str, question: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    info!("Asking question: {}", question);
    let client = Client::new();

    let context = Context::current();
    let carrier = ContextCarrier::new_with_current_context(context);
    let traceparent = carrier.extract_traceparent().unwrap_or_default();

    let payload = serde_json::json!({ "question": question, "traceparent": traceparent });

    let response = client
        .post(&format!("{}/answer", api_url))
        .json(&payload)
        .send()
        .await?;

    if response.status().is_success() {
        let answer: serde_json::Value = response.json().await?;
        info!("Received answer: {}", answer["answer"]);
        Ok(())
    } else {
        info!("Failed to get an answer.");
        Err("Failed to get an answer".into())
    }

}

#[instrument(skip_all)]
async fn check_health(client: &Client, api_url: &str) -> bool {
    let response = client.get(format!("{}/health", api_url)).send().await;

    match response {
        Ok(resp) if resp.status().is_success() => {
            info!("Answer Giver service is healthy.");
            true
        }
        _ => {
            info!("Answer Giver service is not healthy.");
            false
        }
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    setup_tracing_logger("question_asker").unwrap();

    let span = tracing::info_span!("question_asker");
    let _enter = span.enter();

    info!("Let the question asking begin!");

    let client = Client::new();
    let api_url = "http://localhost:3000";

    if !check_health(&client, api_url).await {
        info!("Answer Giver service is not healthy. Exiting.");
        return Ok(());
    }


    if try_authenticate_to_answer_giver(&client, api_url).await.is_err() {
        info!("Authentication failed. Exiting.");
        return Ok(());
    }

    let questions = vec![
        // "What is your name?", 
        // "What is your quest?", 
        // "What time is it?", 
        "How's the weather?",
        "Tell me a joke",
        "What is the meaning of life?",
    ];

    let mut handles = Vec::new();

    for question in questions {
        let api_url = api_url.to_string();
        let question = question.to_string();

        let handle = tokio::spawn(async move {
            let span = tracing::info_span!("ask_question", question = %question);
            span.in_scope(|| {
                info!("Spawning ask_question task");
            });
            // Do not hold the span guard across await
            ask_question(&api_url, &question).await
        });

        // let handle = tokio::spawn(async move {
        //     let _span = tracing::info_span!("ask_question", question = %question).entered();
        //     ask_question(&api_url, &question).await;
        // });

        handles.push(handle);
    }

    for handle in handles {
        let _ = handle.await;
    }

    info!("All questions have been asked.");

    Ok(())
}
