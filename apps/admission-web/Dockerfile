# syntax=docker/dockerfile:1
FROM oven/bun:1.5.0-alpine AS build
WORKDIR /workspace
COPY package.json bunfig.toml bun.lock ./
COPY packages ./packages
COPY apps/admission-web ./apps/admission-web
RUN bun install --frozen-lockfile
RUN bun run --filter admission-web build

FROM nginxinc/nginx-unprivileged:1.31.7-alpine
COPY apps/admission-web/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /workspace/apps/admission-web/dist /usr/share/nginx/html
EXPOSE 8080
