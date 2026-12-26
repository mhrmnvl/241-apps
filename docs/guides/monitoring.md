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

## Stopped services

Container Health does not fire for a stopped container. Add a monitor for every service instead:

1. Open **Network Monitors** and add a monitor with protocol HTTP, run by this server, with the service's `/health` URL as target. The agent uses the host network, so the URL must be reachable from the host, for example a port published on `127.0.0.1`.
2. In the server's alerts, enable **Network Monitor Loss** with a low threshold. It measures loss over one hour, so a higher threshold alerts later.
3. Stop one service, confirm the Telegram message arrives, and start it again.

## Limits

- Only running containers are reported, and only those with a health check can become unhealthy. A stopped container without a `/health` URL raises no alert.
- A running container is checked once a minute and becomes unhealthy after three failures, so this alert comes about three minutes after the fault. The checks of 50 containers every 15 seconds took most of the CPU time of the idle server.
- A server that is completely down cannot send its own alert, because the hub runs on the same server.

Backup failures are reported by the backup scripts, not by Beszel.

## Test

```bash
bash infra/observability/tests/monitoring_smoke.sh
```

The test needs Docker and a free port 8090.
