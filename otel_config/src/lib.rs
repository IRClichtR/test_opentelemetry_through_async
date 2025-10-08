pub mod context;

use opentelemetry::{global};
use opentelemetry_sdk::{trace::{RandomIdGenerator, Sampler, SdkTracerProvider}, Resource};
use opentelemetry::trace::TracerProvider;
use tracing_subscriber::{fmt, layer::SubscriberExt};
use tracing_subscriber::EnvFilter;
use tracing_opentelemetry::{OpenTelemetryLayer};
use tracing_subscriber::util::SubscriberInitExt;


pub fn setup_tracing_logger(service_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let exporter = opentelemetry_stdout::SpanExporter::default();

    let tracer_provider = SdkTracerProvider::builder()
        .with_sampler(Sampler::AlwaysOn)
        .with_id_generator(RandomIdGenerator::default())
        .with_resource(Resource::builder()
            .with_service_name(service_name.to_string())
            .build())
        .with_simple_exporter(exporter)
        .build();

    // get tracer provider and define globally tracer provider
    let tracer = tracer_provider.tracer(service_name.to_string());
    global::set_tracer_provider(tracer_provider);

// https://github.com/open-telemetry/opentelemetry-rust/blob/main/opentelemetry-appender-tracing/examples/basic.rs

// Filter defined according to otel repo example
    let filter = EnvFilter::new("debug")
        .add_directive("hyper=off".parse().unwrap())
        .add_directive("opentelemetry=off".parse().unwrap())
        .add_directive("tonic=off".parse().unwrap())
        .add_directive("h2=off".parse().unwrap())
        .add_directive("reqwest=off".parse().unwrap());

      tracing_subscriber::registry()
        .with(
            fmt::layer()
                .with_writer(std::io::stderr)
                .with_thread_names(true)
                .json() 
        )
        .with(OpenTelemetryLayer::new(tracer)) 
        .with(filter)
        .try_init()
        .map_err(|e| format!("Failed to initialize tracing subscriber: {}", e))?;

    Ok(())
}