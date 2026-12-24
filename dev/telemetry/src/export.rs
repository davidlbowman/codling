//! Sends traces and events over OpenTelemetry, but only if
//! `CODLING_OTLP_ENDPOINT` says where to.

use crate::Fact;
use async_trait::async_trait;
use opentelemetry::logs::{AnyValue, LogRecord, Logger, LoggerProvider};
use opentelemetry::propagation::TextMapPropagator;
use opentelemetry::trace::{TraceContextExt, Tracer};
use opentelemetry::{Context, KeyValue, Value, global};
use opentelemetry_http::{Bytes, HttpClient, HttpError, Request, Response};
use opentelemetry_otlp::{LogExporter, Protocol, SpanExporter, WithExportConfig, WithHttpConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::SdkTracerProvider;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::{Duration, SystemTime};

const ENDPOINT: &str = "CODLING_OTLP_ENDPOINT";
/// Tags runs, so that two ways of doing something can be compared.
const EXPERIMENT: &str = "CODLING_EXPERIMENT";
/// The version of Codling that is being worked on.
const COMMIT: &str = "CODLING_COMMIT";
const NAME: &str = "codling";
/// A server that does not answer must not hold anyone up.
const TIMEOUT: Duration = Duration::from_secs(2);

static EVENTS: OnceLock<SdkLoggerProvider> = OnceLock::new();

fn endpoint() -> Option<String> {
    let endpoint = std::env::var(ENDPOINT).ok()?;
    let endpoint = endpoint.trim_end_matches('/');
    (!endpoint.is_empty()).then(|| endpoint.to_string())
}

/// Runs a whole command, and sends what was recorded when it is done.
pub fn record<T>(command: &str, run: impl FnOnce() -> T) -> T {
    let Some(traces) = endpoint().and_then(|endpoint| connect(&endpoint)) else {
        return run();
    };
    // When an agent runs this, it says which of its steps this belongs to.
    let outside = std::env::var("TRACEPARENT").map(|parent| {
        let carrier = HashMap::from([("traceparent".to_string(), parent)]);
        TraceContextPropagator::new().extract(&carrier)
    });
    let result = {
        let _guard = outside.unwrap_or_default().attach();
        in_span(&format!("codling {command}"), run)
    };
    #[expect(
        clippy::let_underscore_must_use,
        reason = "telemetry that gets lost is not worth an error"
    )]
    let _ = traces.shutdown_with_timeout(TIMEOUT);
    if let Some(events) = EVENTS.get() {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "telemetry that gets lost is not worth an error"
        )]
        let _ = events.shutdown_with_timeout(TIMEOUT);
    }
    result
}

fn connect(endpoint: &str) -> Option<SdkTracerProvider> {
    let spans = SpanExporter::builder()
        .with_http()
        .with_http_client(Client::new())
        .with_protocol(Protocol::HttpBinary)
        .with_endpoint(format!("{endpoint}/v1/traces"))
        .with_timeout(TIMEOUT)
        .build()
        .ok()?;
    let events = LogExporter::builder()
        .with_http()
        .with_http_client(Client::new())
        .with_protocol(Protocol::HttpBinary)
        .with_endpoint(format!("{endpoint}/v1/logs"))
        .with_timeout(TIMEOUT)
        .build()
        .ok()?;
    let version = KeyValue::new("service.version", env!("CARGO_PKG_VERSION"));
    let resource = Resource::builder()
        .with_service_name(NAME)
        .with_attribute(version)
        .build();
    let traces = SdkTracerProvider::builder()
        .with_resource(resource.clone())
        .with_batch_exporter(spans)
        .build();
    let events = SdkLoggerProvider::builder()
        .with_resource(resource)
        .with_batch_exporter(events)
        .build();
    global::set_tracer_provider(traces.clone());
    #[expect(
        clippy::let_underscore_must_use,
        reason = "it is only set once, when a run starts"
    )]
    let _ = EVENTS.set(events);
    Some(traces)
}

/// Records how long `run` takes, within the step that is running now.
pub fn in_span<T>(name: &str, run: impl FnOnce() -> T) -> T {
    let span = global::tracer(NAME).start(name.to_string());
    let _guard = Context::current_with_span(span).attach();
    run()
}

/// Like [`rayon::join`], but both sides stay within the current step.
pub fn join<A: Send, B: Send>(
    a: impl FnOnce() -> A + Send,
    b: impl FnOnce() -> B + Send,
) -> (A, B) {
    let context = Context::current();
    let within = context.clone();
    rayon::join(
        || {
            let _guard = context.attach();
            a()
        },
        || {
            let _guard = within.attach();
            b()
        },
    )
}

/// What is known about a run by the time it ends.
pub struct Facts(Vec<(&'static str, Fact)>);

impl Facts {
    #[expect(
        clippy::new_without_default,
        reason = "an empty one is only the start of one"
    )]
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn add(&mut self, name: &'static str, value: impl Into<Fact>) {
        self.0.push((name, value.into()));
    }

    /// Puts everything on the current step, and in one event that is easy to
    /// count and add up.
    pub fn send(mut self, event: &'static str) {
        let Some(events) = EVENTS.get() else {
            return;
        };
        for (name, variable) in [
            ("codling.experiment", EXPERIMENT),
            ("codling.commit", COMMIT),
        ] {
            self.add(name, std::env::var(variable).unwrap_or_default());
        }
        let logger = events.logger(NAME);
        let mut record = logger.create_log_record();
        record.set_event_name(event);
        record.set_timestamp(SystemTime::now());
        record.set_body(event.into());
        let context = Context::current();
        for (name, fact) in self.0 {
            let (value, any): (Value, AnyValue) = match fact {
                Fact::Text(text) => (text.clone().into(), text.into()),
                Fact::Number(number) => (number.into(), number.into()),
            };
            context.span().set_attribute(KeyValue::new(name, value));
            record.add_attribute(name, any);
        }
        logger.emit(record);
    }
}

/// Lets Claude Code add its own steps to the current one. That leaves out what
/// was said, but includes commands, file names and the email you log in with. If you already collect
/// its telemetry somewhere, that stays as it is.
pub fn claude_environment() -> Vec<(&'static str, String)> {
    let is_set = |name: &str| std::env::var_os(name).is_some();
    let Some(endpoint) = endpoint().filter(|_| !is_set("CLAUDE_CODE_ENABLE_TELEMETRY")) else {
        return Vec::new();
    };
    let context = Context::current();
    let span = context.span().span_context().clone();
    let parent = format!("00-{}-{}-01", span.trace_id(), span.span_id());
    [
        ("TRACEPARENT", parent.as_str()),
        ("CLAUDE_CODE_ENABLE_TELEMETRY", "1"),
        ("CLAUDE_CODE_ENHANCED_TELEMETRY_BETA", "1"),
        ("OTEL_TRACES_EXPORTER", "otlp"),
        ("OTEL_LOGS_EXPORTER", "otlp"),
        ("OTEL_METRICS_EXPORTER", "none"),
        ("OTEL_EXPORTER_OTLP_PROTOCOL", "http/protobuf"),
        ("OTEL_EXPORTER_OTLP_ENDPOINT", &endpoint),
        ("OTEL_LOG_TOOL_DETAILS", "1"),
    ]
    .map(|(name, value)| (name, value.to_string()))
    .to_vec()
}

#[derive(Debug)]
struct Client(ureq::Agent);

impl Client {
    fn new() -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .http_status_as_error(false);
        Self(config.build().into())
    }
}

#[async_trait]
impl HttpClient for Client {
    async fn send_bytes(&self, request: Request<Bytes>) -> Result<Response<Bytes>, HttpError> {
        let (head, mut body) = self.0.run(request.map(|b| b.to_vec()))?.into_parts();
        Ok(Response::from_parts(head, body.read_to_vec()?.into()))
    }
}
