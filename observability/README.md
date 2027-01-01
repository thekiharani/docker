# Local observability

Run `docker compose up -d` in this directory to start `noria_observe`.
The stack uses the existing `norialabs` network and two external volumes for telemetry.
`noria-observability_openobserve_data` holds the OpenObserve history and
`noria-observability_collector_storage` holds the collector’s Docker log offsets.

- [OpenObserve](http://localhost:5080) uses the email in `OPENOBSERVE_USER` and the password in `OPENOBSERVE_PASSWORD`.
- [Collector health](http://localhost:13133/) and [collector metrics](http://localhost:8888/metrics)
  are available on loopback.
- Keep local credentials in `.env`. The collector uses the same OpenObserve account.

## ClickHouse

The local ClickHouse database uses `CLICKHOUSE_USER` and `CLICKHOUSE_PASSWORD`
from `.env`. Its data persists in `noria_observe_clickhouse_data`.

- HTTP on `127.0.0.1:8123` and native client on `127.0.0.1:19000`.
- On the `norialabs` network, use `noria_clickhouse` with ports `8123` and `9000`.

## Logs and metrics

Select the `default` log stream. Expand `docker_stack` in the Fields sidebar to
filter by Compose project. The collector sets `service_name` from the Compose
service and `host_name` to `norialabs-local` unless `OTEL_HOST_NAME` is set.
The older `docker_logs` stream contains the history from Vector.

The collector reads Docker JSON logs from the local engine and collects container
and Linux host metrics every 30 seconds. With OrbStack, host metrics describe
the Docker VM.

## Application telemetry

Send OTLP over HTTP to `http://localhost:4318` or gRPC to `http://localhost:4317`.
From another container on the `norialabs` network, use `noria_otel_collector`
in place of `localhost`.

```ini
OTEL_SERVICE_NAME=billgrid
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318
OTEL_EXPORTER_OTLP_PROTOCOL=http/protobuf
```
