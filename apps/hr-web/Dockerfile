# syntax=docker/dockerfile:1
FROM oven/bun:1.5.0-alpine AS build
WORKDIR /workspace
COPY package.json bunfig.toml bun.lock ./
COPY packages ./packages
COPY apps/hr-web ./apps/hr-web
RUN bun install --frozen-lockfile
RUN bun run --filter hr-web build

FROM nginxinc/nginx-unprivileged:1.31.7-alpine
COPY apps/hr-web/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /workspace/apps/hr-web/dist /usr/share/nginx/html
EXPOSE 8080
