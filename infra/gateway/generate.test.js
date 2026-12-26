import { afterAll, describe, expect, test } from 'bun:test'
import { cpSync, mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import {
  APP_SERVICES,
  SERVICE_ROUTES,
} from '../../packages/vite-config/service-routes.js'
import hosts from '../hosts.json'
import { renderConfig, renderHealthChecks, writeFiles } from './generate.js'

const ROOT = path.resolve(import.meta.dirname, '../..')
const config = renderConfig({
  hosts,
  routes: SERVICE_ROUTES,
  apps: APP_SERVICES,
})
const scratch = mkdtempSync(path.join(tmpdir(), 'gateway-'))
afterAll(() => rmSync(scratch, { recursive: true }))

function serverBlock(text, host) {
  return text.split(/^server \{$/m).find((block) =>
    block
      .match(/server_name (.+);/)?.[1]
      .split(' ')
      .includes(host),
  )
}

function serviceFor(block, url) {
  for (const [, pattern, service] of block.matchAll(
    /location ~ (\S+) \{\s+proxy_pass http:\/\/(\w+)_service;/g,
  ))
    if (new RegExp(pattern).test(url)) return service
}

describe('route map', () => {
  test('names exactly the folders of the repository', () => {
    const folders = readdirSync(path.join(ROOT, 'apps'))
      .filter((name) => name.endsWith('-web'))
      .map((name) => name.slice(0, -'-web'.length))
    expect(Object.keys(APP_SERVICES).sort()).toEqual(folders.sort())
  })

  test.each(Object.entries(SERVICE_ROUTES))(
    '%s has the port of its settings example',
    (service, { port }) => {
      const example = readFileSync(
        path.join(ROOT, `services/${service}-service/.env.example`),
        'utf8',
      )
      expect(example).toMatch(new RegExp(`^PORT=${port}$`, 'm'))
      if (!hosts.notLive.services.includes(service))
        expect(config).toContain(`server ${service}-service:${port} resolve;`)
    },
  )
})

describe('gateway', () => {
  test.each(Object.entries(hosts.apps))(
    '%s sends every prefix of its services to them',
    (app, { host, dev }) => {
      const block = serverBlock(config, dev)
      expect(!host || serverBlock(config, host) === block).toBe(true)
      expect(block).toContain(`proxy_pass http://${app}_web;`)
      for (const [service, { prefixes }] of Object.entries(SERVICE_ROUTES))
        for (const prefix of prefixes) {
          const used = APP_SERVICES[app].services.includes(service)
          const expected = used ? service : undefined
          expect([prefix, serviceFor(block, prefix)]).toEqual([
            prefix,
            expected,
          ])
          expect(serviceFor(block, `${prefix}/1`)).toBe(expected)
          expect(serviceFor(block, `${prefix}x`)).toBeUndefined()
        }
    },
  )

  test('a longer prefix wins over a shorter one of another service', () => {
    const text = renderConfig({
      hosts: {
        apps: { one: { host: 'one.test' } },
        notLive: { apps: [], services: [] },
      },
      routes: {
        first: { port: 1, prefixes: ['/a'] },
        second: { port: 2, prefixes: ['/a/b'] },
      },
      apps: { one: { port: 3, services: ['first', 'second'] } },
    })
    const block = serverBlock(text, 'one.test')
    expect(serviceFor(block, '/a/b/1')).toBe('second')
    expect(serviceFor(block, '/a/c')).toBe('first')
  })

  test('has no block for an app that is not live', () => {
    for (const name of [...hosts.notLive.apps, ...hosts.notLive.services])
      expect(config).not.toContain(name)
    const apps = Object.values(hosts.apps)
    expect(config.match(/^server \{$/gm)).toHaveLength(
      1 + apps.length + apps.filter((app) => app.redirects).length,
    )
  })

  test('refuses a live app that needs a service that is not live', () => {
    expect(() =>
      renderConfig({
        hosts: { ...hosts, notLive: { apps: [], services: ['portal'] } },
        routes: SERVICE_ROUTES,
        apps: APP_SERVICES,
      }),
    ).toThrow('account uses portal, which is not live')
  })
})

test('every app only runs scripts from its own address', () => {
  const apps = config
    .split(/^server \{$/m)
    .filter((block) => block.includes('/_app/'))
  expect(apps).toHaveLength(Object.keys(hosts.apps).length)
  for (const block of apps)
    expect(block).toMatch(
      /^ {4}add_header Content-Security-Policy "script-src 'self'; [^"]+" always;$/m,
    )
})

test('there is one health check for each live service', () => {
  const lines = renderHealthChecks({ hosts, apps: APP_SERVICES })
    .trim()
    .split('\n')
  const live = Object.keys(SERVICE_ROUTES).filter(
    (service) => !hosts.notLive.services.includes(service),
  )
  expect(lines.map((line) => line.split(' ')[1]).sort()).toEqual(
    live.map((service) => `/health/${service}`).sort(),
  )
  for (const line of lines) {
    const [host, url] = line.split(' ')
    expect(serverBlock(config, host)).toContain(`location = ${url} {`)
  }
})

test('a service is checked at an address of production when it has one', () => {
  const entry = (app) => ({ dev: `dev-${app}.test` })
  const text = renderHealthChecks({
    hosts: {
      apps: { a: entry('a'), b: { ...entry('b'), host: 'b.test' } },
      notLive: { apps: [], services: [] },
    },
    apps: { a: { services: ['one', 'two'] }, b: { services: ['two'] } },
  })
  expect(text).toBe('dev-a.test /health/one\nb.test /health/two\n')
})

test('--check finds a change by hand', () => {
  expect(writeFiles({ folder: import.meta.dirname, check: true })).toEqual([])
  for (const file of ['nginx.conf', 'health-checks.txt'])
    cpSync(path.join(import.meta.dirname, file), path.join(scratch, file))
  expect(writeFiles({ folder: scratch, check: true })).toEqual([])
  const file = path.join(scratch, 'nginx.conf')
  Bun.spawnSync(['sed', '-i', 's/11m/12m/', file])
  expect(writeFiles({ folder: scratch, check: true })).toEqual(['nginx.conf'])
})
