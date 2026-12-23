FROM alpine:3.22@sha256:49340b346798875b5592e5d420241f2f9cfba5f47e62ebb1446a1b34734e898f AS stand-in
RUN apk add --no-cache busybox-extras postgresql16-client \
 && mkdir -p /www /old/health \
 && echo "page of the new system" >/www/index.html \
 && echo ok | tee /www/health >/www/gateway-health \
 && echo "page of the old system" >/old/index.html \
 && echo ok >/old/health/identity
COPY infra/move/tests/server/stand_in.sh /usr/local/bin/service
COPY services /services
ARG PORT=8080
ENV PORT=$PORT
USER 65532
HEALTHCHECK --interval=2s --start-period=20s CMD wget -qO /dev/null "http://127.0.0.1:$PORT/health"
ENTRYPOINT ["/usr/local/bin/service"]

FROM ubuntu:24.04@sha256:541f4bc68ba6724c7bbf055e3f8e9fd1be134f690a5521a22e7904249ed82f09 AS server
RUN apt-get update -qq \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
    age ca-certificates curl docker.io docker-compose-v2 git iproute2 iptables nginx openssl postgresql python3 rclone sudo \
 && rm -rf /var/lib/apt/lists/*
COPY infra/move/tests/server/systemctl.sh /usr/local/bin/systemctl
COPY infra/move/tests/server/start.sh infra/move/tests/server/setup.sh /
VOLUME /var/lib/docker
CMD ["/start.sh"]
