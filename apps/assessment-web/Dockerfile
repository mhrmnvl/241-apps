# syntax=docker/dockerfile:1
FROM oven/bun:1.4.4-alpine AS build
WORKDIR /workspace
COPY package.json bunfig.toml bun.lock ./
COPY packages ./packages
COPY apps/assessment-web ./apps/assessment-web
RUN bun install --frozen-lockfile
RUN bun run --filter assessment-web build

FROM nginxinc/nginx-unprivileged:1.30.5-alpine
COPY apps/assessment-web/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /workspace/apps/assessment-web/dist /usr/share/nginx/html
EXPOSE 8080
