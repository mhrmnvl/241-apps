import {
  afterAll,
  afterEach,
  beforeAll,
  describe,
  expect,
  test,
} from 'bun:test'
import {
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs'
import { createServer as createHttpServer } from 'node:http'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { createServer } from 'vite'
import previousRoutes from './fixtures/previous-routes.json'
import { buildServiceProxy, defineAppConfig } from './index.js'
import { APP_SERVICES, SERVICE_ROUTES } from './service-routes.js'

const APPS = path.resolve(import.meta.dirname, '../../apps')

function ruleFor(proxy, url) {
  const key = Object.keys(proxy).find((pattern) =>
    new RegExp(pattern).test(url),
  )
  return key ? proxy[key] : undefined
}

function targetOf(proxy, url) {
  const rule = ruleFor(proxy, url)
  return rule && !rule.bypass ? rule.target : undefined
}

describe('service routes', () => {
  test('lists every web app with its own port', () => {
    const ports = Object.values(APP_SERVICES).map(({ port }) => port)
    expect(Object.keys(APP_SERVICES)).toHaveLength(14)
    expect(new Set(ports).size).toBe(14)
    for (const app of Object.keys(APP_SERVICES))
      expect(existsSync(path.join(APPS, `${app}-web`, 'vite.config.ts'))).toBe(
        true,
      )
  })

  test('sends every earlier prefix of an app to the same service', () => {
    for (const [app, services] of Object.entries(previousRoutes)) {
      const proxy = buildServiceProxy(APP_SERVICES[app].services)
      for (const [service, prefixes] of Object.entries(services))
        for (const prefix of prefixes) {
          const target = `http://localhost:${SERVICE_ROUTES[service].port}`
          for (const url of [prefix, `${prefix}/1`, `${prefix}?page=2`])
            expect([app, url, targetOf(proxy, url)]).toEqual([app, url, target])
        }
    }
  })

  test('keeps page addresses apart from the API paths of the app', () => {
    const clashes = []
    for (const [app, { services }] of Object.entries(APP_SERVICES)) {
      const file = path.join(
        APPS,
        `${app}-web/src/app/providers/routeAccess.json`,
      )
      if (!existsSync(file)) continue
      const proxy = buildServiceProxy(services)
      for (const page of Object.keys(JSON.parse(readFileSync(file, 'utf8'))))
        if (targetOf(proxy, page)) clashes.push(`${app} ${page}`)
    }
    expect(clashes).toEqual([])
  })
})

describe('buildServiceProxy', () => {
  const routes = {
    first: { port: 1, prefixes: ['/a', '/payroll'] },
    second: { port: 2, prefixes: ['/a/b', '/payroll-runs'] },
  }

  afterEach(() => {
    delete process.env.FIRST_SERVICE_URL
  })

  test('prefers the longer prefix and matches whole path parts only', () => {
    const proxy = buildServiceProxy(['first', 'second'], routes)
    expect(targetOf(proxy, '/a/b/c')).toBe('http://localhost:2')
    expect(targetOf(proxy, '/a/c')).toBe('http://localhost:1')
    expect(targetOf(proxy, '/payroll-runs?x=1')).toBe('http://localhost:2')
    expect(targetOf(proxy, '/payrolls')).toBeUndefined()
  })

  test('refuses a prefix that two services own', () => {
    expect(() =>
      buildServiceProxy(['first'], {
        first: { port: 1, prefixes: ['/a'] },
        second: { port: 2, prefixes: ['/a'] },
      }),
    ).toThrow('/a')
  })

  test('takes the service address from the environment', () => {
    process.env.FIRST_SERVICE_URL = 'http://other:9'
    expect(targetOf(buildServiceProxy(['first'], routes), '/a')).toBe(
      'http://other:9',
    )
  })

  test('answers health checks per service', () => {
    const rule = ruleFor(buildServiceProxy(['first'], routes), '/health/first')
    expect(rule.target).toBe('http://localhost:1')
    expect(rule.rewrite('/health/first')).toBe('/health')
  })
})

describe('defineAppConfig', () => {
  const root = mkdtempSync(path.join(tmpdir(), 'vite-config-'))
  let api
  let server
  let address

  beforeAll(async () => {
    writeFileSync(path.join(root, 'index.html'), '<div id="app"></div>')
    api = createHttpServer((request, response) =>
      response.end(`api ${request.url}`),
    )
    await new Promise((resolve) => api.listen(0, '127.0.0.1', resolve))
    process.env.IDENTITY_SERVICE_URL = `http://127.0.0.1:${api.address().port}`
    const config = defineAppConfig({
      root,
      app: 'counseling',
      extra: { server: { port: 0, host: '127.0.0.1' }, logLevel: 'silent' },
    })({ mode: 'development', command: 'serve' })
    server = await createServer({ ...config, root, configFile: false })
    await server.listen()
    address = `http://127.0.0.1:${server.httpServer.address().port}`
  })

  afterAll(async () => {
    delete process.env.IDENTITY_SERVICE_URL
    await server?.close()
    api?.close()
    rmSync(root, { recursive: true, force: true })
  })

  const get = (url, mode) =>
    fetch(address + url, {
      headers: { 'sec-fetch-mode': mode, accept: 'text/html,*/*' },
    })

  test('passes the API paths of the app to its service', async () => {
    expect(await (await get('/users?page=2', 'cors')).text()).toBe(
      'api /users?page=2',
    )
  })

  test('answers 404 to a request for a service the app does not use', async () => {
    expect((await get('/students?page=1', 'cors')).status).toBe(404)
  })

  test('still opens a page whose address belongs to such a service', async () => {
    const response = await get('/students/1', 'navigate')
    expect(response.status).toBe(200)
    expect(await response.text()).toContain('id="app"')
  })

  test('merges the extra options of one app', () => {
    const config = defineAppConfig({
      root,
      app: 'exam',
      extra: { build: { rolldownOptions: { output: { minify: false } } } },
    })
    const built = config({ mode: 'production', command: 'build' })
    expect(built.build.outDir).toBe('dist')
    expect(built.build.rolldownOptions.output.minify).toBe(false)
    expect(built.server.port).toBe(APP_SERVICES.exam.port)
    expect(config({ mode: 'development', command: 'build' }).build.outDir).toBe(
      'dist-dev',
    )
  })
})
