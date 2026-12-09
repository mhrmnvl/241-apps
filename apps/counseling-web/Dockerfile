# syntax=docker/dockerfile:1
FROM oven/bun:1.4.4-alpine AS build
WORKDIR /workspace
COPY package.json bunfig.toml bun.lock ./
COPY packages ./packages
COPY apps/counseling-web ./apps/counseling-web
RUN bun install --frozen-lockfile
RUN bun run --filter counseling-web build

FROM nginxinc/nginx-unprivileged:1.30.5-alpine
COPY apps/counseling-web/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /workspace/apps/counseling-web/dist /usr/share/nginx/html
EXPOSE 8080
