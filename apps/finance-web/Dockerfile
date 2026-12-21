# syntax=docker/dockerfile:1
FROM oven/bun:1.4.5-alpine AS build
WORKDIR /workspace
COPY package.json bunfig.toml bun.lock ./
COPY packages ./packages
COPY apps/finance-web ./apps/finance-web
RUN bun install --frozen-lockfile
RUN bun run --filter finance-web build

FROM nginxinc/nginx-unprivileged:1.31.7-alpine
COPY apps/finance-web/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /workspace/apps/finance-web/dist /usr/share/nginx/html
EXPOSE 8080
