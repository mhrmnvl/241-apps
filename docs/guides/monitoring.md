# Monitoring

Beszel shows host and container metrics and sends alerts to Telegram. The hub listens only on the server's loopback address.

## Start

```bash
docker compose -f infra/observability/compose.monitoring.yaml up -d beszel
ssh -L 8090:127.0.0.1:8090 mts241
```

Open <http://127.0.0.1:8090> and create the first admin account.

## Add the server

1. Choose **Add System**. Use `/beszel_socket/beszel.sock` as **Host / IP**.
2. Copy the public key and token into `/etc/241-apps/monitoring.env` (mode 600), using the names in `infra/observability/monitoring.env.example`.
3. Start the agent:

```bash
docker compose --env-file /etc/241-apps/monitoring.env -f infra/observability/compose.monitoring.yaml up -d
```

## Telegram

In **Settings**, then **Notifications**, add this URL with the bot token and chat id, and send a test notification:

```text
telegram://<bot-token>@telegram?chats=<chat-id>
```

## Alerts

Open the bell icon on the system and enable:

- **Status**: the server or agent is down
- **Container Health**: a container reports unhealthy
- **Disk Usage**: above 85 %
- **Memory Usage**: above 90 % for 5 minutes

## Limits

- Beszel does not alert when a container is stopped. Only running containers are reported, and only those with a health check can become unhealthy. `restart: unless-stopped` brings crashed containers back.
- A server that is completely down cannot send its own alert, because the hub runs on the same server.

Backup failures are reported by the backup scripts, not by Beszel.

## Test

```bash
bash infra/observability/tests/monitoring_smoke.sh
```

The test needs Docker and a free port 8090.
