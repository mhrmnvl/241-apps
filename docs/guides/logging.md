# Logging

Vector reads the output of every container and the Nginx access log, and sends them to VictoriaLogs. Logs are kept for 30 days.

## Start

```bash
docker compose -f infra/observability/compose.observability.yaml up -d
```

The Nginx log directory is `/var/log/nginx`. Set `NGINX_LOG_DIR` to use another one. Only `access.log` in that directory is read.

## Open the UI

VictoriaLogs listens only on the server's loopback address. Open an SSH tunnel, then browse to <http://127.0.0.1:9428/select/vmui/>.

```bash
ssh -L 9428:127.0.0.1:9428 mts241
```

## Fields

- `service`: compose service name, the container name for other containers, or `nginx`
- `level`, `target`, `module`: taken from JSON log lines when present
- `request_id`, `method`, `path`: the request in which the line was written. `path` is the route (`/students/{id}`), without ids and query
- `_msg`: the message, or the whole line when it is not JSON

## Query examples

Errors in the last hour:

```logsql
_time:1h level:ERROR
```

Everything about one request. The gateway gives every request an id and the answer carries it in the header `x-request-id`:

```logsql
request_id:"3f1c2a9e-0000-0000-0000-000000000000"
```

Slow requests, over 1 second:

```logsql
_time:1h service:nginx | extract "rt=<request_time> " from _msg | filter request_time:>1
```

This needs `rt=$request_time ` in the Nginx `log_format`. The default `combined` format has no request time.

## Test

```bash
bash infra/observability/tests/logging_smoke.sh
```

The test needs Docker and a free port 9428.
