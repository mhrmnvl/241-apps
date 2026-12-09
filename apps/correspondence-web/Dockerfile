# syntax=docker/dockerfile:1
FROM oven/bun:1.4.4-alpine AS build
WORKDIR /workspace
COPY package.json bunfig.toml bun.lock ./
COPY packages ./packages
COPY apps/correspondence-web ./apps/correspondence-web
RUN bun install --frozen-lockfile
RUN bun run --filter correspondence-web build

FROM nginxinc/nginx-unprivileged:1.30.5-alpine
COPY apps/correspondence-web/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /workspace/apps/correspondence-web/dist /usr/share/nginx/html
EXPOSE 8080
