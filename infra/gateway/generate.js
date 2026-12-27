import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import {
  APP_SERVICES,
  SERVICE_ROUTES,
} from '../../packages/vite-config/service-routes.js'
import hosts from '../hosts.json'

function liveServices({ hosts, apps }) {
  const services = new Set()
  for (const app of Object.keys(hosts.apps))
    for (const service of apps[app].services) {
      if (hosts.notLive.services.includes(service))
        throw new Error(`${app} uses ${service}, which is not live`)
      services.add(service)
    }
  return [...services].sort()
}

function escapePattern(prefix) {
  return prefix.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
}

function upstream(name, server) {
  return `upstream ${name} {
    zone ${name} 64k;
    server ${server} resolve;
}`
}

function securityHeaders(pad) {
  return [
    `add_header X-Frame-Options "SAMEORIGIN" always;`,
    `add_header X-Content-Type-Options "nosniff" always;`,
    `add_header Content-Security-Policy "script-src 'self'; frame-ancestors 'self'; object-src 'none'; base-uri 'self'" always;`,
  ]
    .map((line) => `${pad}${line}`)
    .join('\n')
}

function redirectBlock({ host, redirects = [] }) {
  if (redirects.length === 0) return []
  return [
    `server {
    listen 8080;
    server_name ${redirects.join(' ')};
    return 301 https://${host}$request_uri;
}`,
  ]
}

function siteFileLocations(service) {
  return ['/robots.txt', '/sitemap.xml']
    .map(
      (file) =>
        `    location = ${file} { proxy_pass http://${service}_service; }\n`,
    )
    .join('')
}

function linkPreviewMap(app, service) {
  return `map "$uri $http_user_agent" $${app}_page {
    default ${app}_web;
    "~^[^. ]* .*(facebookexternalhit|WhatsApp/|TelegramBot|Twitterbot|LinkedInBot|Slackbot|Discordbot)" ${service}_service;
}`
}

function appBlock(app, { host, dev, linkPreviews }, routes, services) {
  const prefixes = services
    .flatMap((service) =>
      routes[service].prefixes.map((prefix) => [prefix, service]),
    )
    .sort(([a], [b]) => b.length - a.length || (a < b ? -1 : 1))
    .map(
      ([prefix, service]) =>
        `    location ~ ^${escapePattern(prefix)}(/|$) { proxy_pass http://${service}_service; }`,
    )
    .join('\n')
  const health = [...services]
    .sort()
    .map(
      (service) =>
        `    location = /health/${service} { proxy_pass http://${service}_service/health; }`,
    )
    .join('\n')
  return `server {
    listen 8080;
    server_name ${[host, dev].filter(Boolean).join(' ')};

${securityHeaders('    ')}

${prefixes}
${health}
${linkPreviews ? siteFileLocations(linkPreviews) : ''}
    location ^~ /_app/ {
        proxy_pass http://${app}_web;
        access_log off;
    }

    location = /index.html {
        proxy_pass http://${app}_web;
    }

    location / {
        default_type application/json;
        if ($serve_page = 0) {
            return 404 '{"statusCode":404,"message":"Route not handled by gateway"}';
        }
        proxy_pass http://${linkPreviews ? `$${app}_page` : `${app}_web`};
    }
}`
}

export function renderConfig({ hosts, routes, apps }) {
  const live = Object.entries(hosts.apps).sort(([a], [b]) => (a < b ? -1 : 1))
  const blocks = [
    ...liveServices({ hosts, apps }).map((service) =>
      upstream(
        `${service}_service`,
        `${service}-service:${routes[service].port}`,
      ),
    ),
    ...live.map(([app]) => upstream(`${app}_web`, `${app}-web:8080`)),
    `map $http_sec_fetch_mode $serve_page {
    default       1;
    "cors"        0;
    "same-origin" 0;
}`,
    ...live
      .filter(([, { linkPreviews }]) => linkPreviews)
      .map(([app, { linkPreviews }]) => linkPreviewMap(app, linkPreviews)),
    `server {
    listen 8080 default_server;

    location = /gateway-health {
        access_log off;
        return 200;
    }

    location / {
        return 404;
    }
}`,
    ...live.flatMap(([app, entry]) => [
      ...redirectBlock(entry),
      appBlock(app, entry, routes, apps[app].services),
    ]),
  ]
  return `resolver 127.0.0.11 valid=10s ipv6=off;
resolver_timeout 2s;
server_tokens off;
client_max_body_size 11m;

proxy_http_version 1.1;
proxy_request_buffering off;
proxy_max_temp_file_size 0;
proxy_read_timeout 75s;
proxy_set_header Host              $host;
proxy_set_header X-Real-IP         $remote_addr;
proxy_set_header X-Forwarded-For   $proxy_add_x_forwarded_for;
proxy_set_header X-Forwarded-Proto https;
proxy_set_header X-Provisioning-Token "";
proxy_set_header X-Request-Id      $request_id;

gzip on;
gzip_proxied any;
gzip_vary on;
gzip_types application/json application/javascript text/javascript text/css image/svg+xml;

${blocks.join('\n\n')}
`
}

export function renderHealthChecks({ hosts, apps }) {
  const live = Object.keys(hosts.apps).sort()
  return liveServices({ hosts, apps })
    .map((service) => {
      const entries = live
        .filter((name) => apps[name].services.includes(service))
        .map((name) => hosts.apps[name])
      const { host, dev } =
        hosts.apps[service] ?? entries.find((entry) => entry.host) ?? entries[0]
      return `${host ?? dev} /health/${service}\n`
    })
    .join('')
}

export function writeFiles({ folder, check }) {
  const source = { hosts, routes: SERVICE_ROUTES, apps: APP_SERVICES }
  const files = {
    'nginx.conf': renderConfig(source),
    'health-checks.txt': renderHealthChecks(source),
  }
  const changed = Object.keys(files).filter((name) => {
    const file = path.join(folder, name)
    return !existsSync(file) || readFileSync(file, 'utf8') !== files[name]
  })
  if (!check)
    for (const name of changed)
      writeFileSync(path.join(folder, name), files[name])
  return changed
}

if (import.meta.main) {
  const check = process.argv.includes('--check')
  const changed = writeFiles({ folder: import.meta.dirname, check })
  for (const name of changed)
    console.log(`${check ? 'out of date' : 'wrote'}: infra/gateway/${name}`)
  if (check && changed.length > 0) process.exitCode = 1
}
