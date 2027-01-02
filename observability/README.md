# Local observability

OpenObserve, ClickHouse and the OpenTelemetry Collector run in `noria` using
the root `.env`. The collector sends telemetry to `openobserve` over
the shared `norialabs` network.

For a fresh setup, create the external volumes once before starting the services.

```sh
docker volume create noria_openobserve_data
docker volume create noria_clickhouse_data
docker volume create otel_storage
```

`noria_openobserve_data` holds OpenObserve history and
`otel_storage` holds the collector’s Docker log offsets.

Start the three services from the repository root.

```sh
docker compose up -d openobserve clickhouse otel
```

- [OpenObserve](http://localhost:5080) uses the email in `OPENOBSERVE_USER` and the password in `OPENOBSERVE_PASSWORD`.
- [Collector health](http://localhost:13133/) and [collector metrics](http://localhost:8888/metrics)
  are available on loopback.

## ClickHouse

The local ClickHouse database uses `CLICKHOUSE_USER` and `CLICKHOUSE_PASSWORD`
from `.env`. Its data persists in `noria_clickhouse_data`.

- HTTP on `127.0.0.1:8123` and native client on `127.0.0.1:19000`.
- On the `norialabs` network, use `clickhouse` with ports `8123` and `9000`.

## Logs and metrics

Select the `default` log stream. Expand `docker_stack` in the Fields sidebar to
filter by Compose project. The collector sets `service_name` from the Compose
service and `host_name` to `norialabs-local` unless `OTEL_HOST_NAME` is set.
The older `docker_logs` stream contains the history from Vector.

The collector reads Docker JSON logs from the local engine and collects container
and Linux host metrics every 30 seconds. With OrbStack, host metrics describe
the Docker VM.

## Direct application logging

Send application logs straight to OpenObserve over HTTP. This works with PHP,
Go and Rust processes on the host or in containers. The application logger
posts JSON to `/api/default/applications/_json` using HTTP Basic authentication.
In [OpenObserve](http://localhost:5080), select **Logs**, choose the
`applications` stream and filter by `service`, `level` or `message`.

Set these variables in the application's environment. Use an OpenObserve
account with ingestion access. Keep the password in the application's local
secret store or ignored environment file.

```dotenv
OPENOBSERVE_URL=http://127.0.0.1:5080
OPENOBSERVE_USER=
OPENOBSERVE_PASSWORD=
```

Use `http://openobserve:5080` from a container on `norialabs`, or
`http://host.docker.internal:5080` from a container using the host port.
Use HTTPS for a remote server.

### Laravel for Go

SiteBooks, BillGrid and CRM support `openobserve` as an extra destination.
Set these values in each application's local `.env` alongside the connection
variables, then restart the app and any separate workers.

```dotenv
LOG_CHANNEL=stderr,daily
LOG_DESTINATIONS=stderr,openobserve
LOG_LEVEL=debug
```

Laravel's `LOG_CHANNEL` controls console output and daily files. Add
`openobserve` to `LOG_DESTINATIONS` to forward records after redaction.
For CRM with CloudWatch,
use `LOG_DESTINATIONS=stderr,cloudwatch,openobserve`. BillGrid's API uses
its existing CloudWatch configuration alongside `LOG_DESTINATIONS`.

To check delivery, visit the app's `/up` endpoint and look for `GET /up 200`
in the `applications` stream. Filter by `service` using `sitebooks`,
`billgrid` or `crm`, or search for the response's `X-Request-Id` in
`request_id`.

For application activity, filter by `event` or `provider`. BillGrid and
SiteBooks log payment callbacks, and CRM logs incoming WhatsApp webhooks.
Add `log_group`, `log_stream` and `body` to the results columns. All three apps
use the BillGrid CloudWatch JSON format with `time` in UTC, uppercase
`level`, `msg`, `domain`, and the event's structured fields. BillGrid and
CRM send the same JSON to CloudWatch and OpenObserve when both destinations
are enabled. SiteBooks uses the same formatter for OpenObserve.
OpenObserve indexes the individual fields for filtering. Payment
context includes available references, amounts, and outcomes. WhatsApp
events include counts and workspace IDs. Error records include `stack`,
with the Go call frames at the logging site when Laravel supplies no panic
stack.

The formatter uses `TRANSACTION_LOG_LEVEL` for the `transactions` domain.
It routes general records to `logger-YYYY-MM-DD`, errors and warnings to
`errors-YYYY-MM-DD`, and payment callbacks to `transactions-YYYY-MM-DD`.
An explicit `log_domain` or `channel` selects the corresponding stream.
Use `CLOUDWATCH_LOG_STREAM` to override the stream template with `{domain}`
and `{date}` placeholders.
With `LOG_LEVEL=warning` and `TRANSACTION_LOG_LEVEL=info`, OpenObserve receives
transaction info events alongside warnings and errors. The normal console
threshold still applies to stderr.

To link logs with distributed traces, also set these variables in the app's
environment. Use the app's own name for `OTEL_SERVICE_NAME`.

```dotenv
OTEL_SERVICE_NAME=sitebooks
OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:4318
OTEL_TRACES_SAMPLER=always_on
OTEL_SDK_DISABLED=false
```

From a container on `norialabs`, use `http://otel:4318`.
Copy `trace_id` from the expanded log into **Traces** to inspect the spans
for that operation. The collector sends traces to the `default` trace stream.

### Rust

Copy [openobserve.rs](openobserve.rs) into `src/` in a Rust application using
`tracing`. Add these dependencies to the application's `Cargo.toml`.

```toml
[dependencies]
reqwest = { version = "0.13", features = ["blocking", "json"] }
serde_json = "1"
tracing = "0.1"
tracing-appender = "0.2"
tracing-subscriber = { version = "0.3", features = ["json"] }
```

Keep the guard alive until shutdown. If the application already has a
subscriber, add the writer to its JSON layer instead of initializing twice.

```rust
mod openobserve;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (writer, _guard) = openobserve::writer("my-app", "local")?;
    tracing_subscriber::fmt()
        .json()
        .flatten_event(true)
        .with_max_level(tracing::Level::DEBUG)
        .with_writer(writer)
        .init();
    tracing::debug!("Application logging started");
    Ok(())
}
```

These destinations forward new records emitted by the configured loggers.
The Go senders retry transient delivery failures within a four-second window.
The in-memory queue can drop records during a sustained outage.
The collector still puts Docker console output in `default`, so an event
written to both destinations can appear in both streams. Keep the file or
CloudWatch destination for records that must survive a logging outage.

## Application telemetry

Send OTLP over HTTP to `http://localhost:4318` or gRPC to `http://localhost:4317`.
From another container on the `norialabs` network, use `otel`
in place of `localhost`.

```ini
OTEL_SERVICE_NAME=billgrid
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318
OTEL_EXPORTER_OTLP_PROTOCOL=http/protobuf
```
