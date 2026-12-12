# syntax=docker/dockerfile:1
FROM oven/bun:1.4.4-alpine AS build
WORKDIR /workspace
COPY package.json bunfig.toml bun.lock ./
COPY packages ./packages
COPY apps/inventory-web ./apps/inventory-web
RUN bun install --frozen-lockfile
RUN bun run --filter inventory-web build

FROM nginxinc/nginx-unprivileged:1.30.5-alpine
COPY apps/inventory-web/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /workspace/apps/inventory-web/dist /usr/share/nginx/html
EXPOSE 8080
