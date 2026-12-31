import { afterAll, describe, expect, test } from 'bun:test'
import {
  existsSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'

const ROOT = path.resolve(import.meta.dirname, '../..')
const read = (file) => readFileSync(path.join(ROOT, file), 'utf8')
const { apps, notLive } = JSON.parse(read('infra/hosts.json'))

function names(folder, suffix) {
  return readdirSync(path.join(ROOT, folder), { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && entry.name.endsWith(suffix))
    .map((entry) => entry.name.slice(0, -suffix.length))
    .sort()
}

const SERVICES = names('services', '-service')
const APPS = names('apps', '-web')

const TAGS = Object.fromEntries(
  [
    ...SERVICES.map((name) => `${name}-service`),
    ...APPS.map((name) => `${name}-web`),
    'gateway',
  ].map((name) => [`${name.replaceAll('-', '_').toUpperCase()}_TAG`, name]),
)

const settings = mkdtempSync(path.join(tmpdir(), 'settings-'))
for (const name of SERVICES)
  writeFileSync(path.join(settings, `${name}-service.env`), `OWNER=${name}\n`)
afterAll(() => rmSync(settings, { recursive: true }))

function composeConfig(tags, extra = {}) {
  const run = Bun.spawnSync(
    [
      'docker',
      'compose',
      '-f',
      'infra/compose/compose.yaml',
      'config',
      '--format',
      'json',
    ],
    {
      cwd: ROOT,
      env: {
        PATH: process.env.PATH,
        HOME: process.env.HOME,
        SETTINGS_DIR: settings,
        ...tags,
        ...extra,
      },
    },
  )
  if (!run.success) throw new Error(run.stderr.toString())
  return JSON.parse(run.stdout.toString())
}

const compose = composeConfig(TAGS)
const everywhere = composeConfig(TAGS, { COMPOSE_PROFILES: 'dev' })
const containers = Object.entries(everywhere.services)
const live = (suffix, { services } = everywhere) =>
  Object.keys(services)
    .filter((name) => name.endsWith(suffix))
    .map((name) => name.slice(0, -suffix.length))
    .sort()

describe('names', () => {
  test('every folder is live or listed as not live, never both', () => {
    expect([...live('-service'), ...notLive.services].sort()).toEqual(SERVICES)
    expect([...live('-web'), ...notLive.apps].sort()).toEqual(APPS)
  })

  test('each site runs the apps that have an address there', () => {
    const named = (site) =>
      Object.keys(apps)
        .filter((name) => apps[name][site])
        .sort()
    expect(named('dev')).toEqual(live('-web'))
    expect(named('host')).toEqual(live('-web', compose))
  })

  test('nothing but the gateway, services and apps runs', () => {
    expect(containers).toHaveLength(
      1 + live('-service').length + live('-web').length,
    )
  })

  test('every image is tagged with its own key', () => {
    for (const [name, { image }] of containers)
      expect(image).toBe(`ghcr.io/mts241alikhlash/241-apps/${name}:${name}`)
  })

  test('a missing key stops Compose', () => {
    expect(() => composeConfig({ ...TAGS, EMPLOYEE_WEB_TAG: '' })).toThrow(
      'EMPLOYEE_WEB_TAG',
    )
  })
})

describe('ports', () => {
  test.each(SERVICES)('%s-service has one port everywhere', (name) => {
    const folder = `services/${name}-service`
    const example = read(`${folder}/.env.example`).match(/^PORT=(\d+)$/m)?.[1]
    const config = ['config.rs', 'config/mod.rs']
      .map((file) => `${folder}/src/${file}`)
      .find((file) => existsSync(path.join(ROOT, file)))
    const code = read(config).match(/DEFAULT_PORT: u16 = (\d+);/)?.[1]
    expect(read(`${folder}/src/main.rs`)).toContain('dispatch(DEFAULT_PORT,')
    expect(example).toBeString()
    expect(code).toBe(example)
  })

  test('only the gateway is published, on the loopback address', () => {
    const published = containers.flatMap(([name, { ports = [] }]) =>
      ports.map((port) => [name, port.host_ip, port.published, port.target]),
    )
    expect(published).toEqual([['gateway', '127.0.0.1', '8082', 8080]])
  })
})

describe('containers', () => {
  const limitOf = (name) =>
    name === 'gateway' ? 64 : name.endsWith('-web') ? 32 : 128

  test.each(containers)('%s is restricted', (name, container) => {
    expect(container.read_only).toBe(true)
    expect(container.cap_drop).toEqual(['ALL'])
    expect(container.security_opt).toEqual(['no-new-privileges:true'])
    expect(container.restart).toBe('unless-stopped')
    expect(Number(container.mem_limit)).toBe(limitOf(name) * 1024 * 1024)
    expect(container.logging).toEqual({
      driver: 'json-file',
      options: { 'max-size': '10m', 'max-file': '3' },
    })
    expect(container.tmpfs).toEqual(
      name.endsWith('-service') ? undefined : ['/tmp'],
    )
  })

  test('each service reads its own settings file', () => {
    const folders = read('infra/compose/compose.yaml').matchAll(
      /\$\{SETTINGS_DIR:-([^}]+)\}/g,
    )
    expect([...new Set([...folders].map((match) => match[1]))]).toEqual([
      '/etc/241-apps/services',
    ])
    for (const name of live('-service'))
      expect(everywhere.services[`${name}-service`].environment.OWNER).toBe(
        name,
      )
  })

  test('networks exist already, and only assessment reaches RDM', () => {
    expect(compose.name).toBe('241-apps-platform')
    expect(Object.values(compose.networks)).toEqual([
      expect.objectContaining({ name: '241-apps', external: true }),
      expect.objectContaining({ name: 'rdm41_default', external: true }),
    ])
    const onRdm = containers.filter(([, { networks }]) => 'rdm' in networks)
    expect(onRdm.map(([name]) => name)).toEqual(['assessment-service'])
    for (const [, { networks }] of containers)
      expect(networks).toHaveProperty('platform')
  })
})

describe('health checks', () => {
  const seconds = (text) =>
    [...text.matchAll(/(\d+)([ms])/g)].reduce(
      (total, [, count, unit]) => total + count * (unit === 'm' ? 60 : 1),
      0,
    )
  const [, image] = read('services/Dockerfile').match(/^HEALTHCHECK (.*) \\$/m)
  const option = (name) => image.match(new RegExp(`--${name}=(\\S+)`))[1]
  const ofServices = {
    interval: seconds(option('interval')),
    timeout: seconds(option('timeout')),
    start_period: seconds(option('start-period')),
    retries: Number(option('retries')),
  }

  test('are rare once a container runs, and the same everywhere', () => {
    expect(ofServices.interval).toBe(60)
    for (const { healthcheck } of Object.values(composeConfig(TAGS).services))
      if (healthcheck)
        expect({
          interval: seconds(healthcheck.interval),
          timeout: seconds(healthcheck.timeout),
          start_period: seconds(healthcheck.start_period),
          retries: healthcheck.retries,
        }).toEqual(ofServices)
  })

  test('call a broken container unhealthy before the deploy stops waiting', () => {
    const [, wait] = read('infra/scripts/deploy.sh').match(
      /--wait-timeout (\d+)/,
    )
    const { interval, timeout, start_period, retries } = ofServices
    expect(start_period + retries * (interval + timeout)).toBeLessThan(
      Number(wait),
    )
  })
})

describe('the dev site', () => {
  const values = Object.fromEntries(
    read('infra/dev-site.conf')
      .trim()
      .split('\n')
      .map((line) => line.split('=')),
  )

  test('has its own project, port, networks, images and memory', () => {
    const dev = composeConfig(TAGS, { ...values, SETTINGS_DIR: settings })
    expect(Object.keys(dev.services)).toEqual(Object.keys(everywhere.services))
    expect(dev.name).toBe('241-apps-dev')
    expect(Object.values(dev.networks)).toEqual([
      expect.objectContaining({ name: '241-apps-dev', external: true }),
      expect.objectContaining({ name: '241-apps-dev-rdm', external: true }),
    ])
    expect(dev.services.gateway.ports).toEqual([
      expect.objectContaining({ host_ip: '127.0.0.1', published: '8083' }),
    ])
    for (const [name, container] of Object.entries(dev.services)) {
      expect(container.image).toBe(`ghcr.io/mhrmnvl/241-apps/${name}:${name}`)
      expect(container.cgroup_parent).toBe('mts241dev.slice')
      expect(everywhere.services[name].cgroup_parent).toBeUndefined()
    }
  })

  test('sets every value that production has a default for', () => {
    const used = [
      'infra/compose/compose.yaml',
      'infra/scripts/deploy.sh',
      'infra/scripts/deploy-entry.sh',
      'infra/host/install-site.sh',
    ].flatMap((file) =>
      [...read(file).matchAll(/\$\{([A-Z_]+):-/g)].map((match) => match[1]),
    )
    const local = ['DEPLOY_ROOT', 'NGINX_DIR', 'NGINX_BACKUP_DIR', 'NGINX_BIN']
    const allowed = [...local, 'SYSTEMCTL_BIN', 'SSH_ORIGINAL_COMMAND']
    expect(
      used.filter((name) => !(name in values) && !allowed.includes(name)),
    ).toEqual([])
    expect(values.SETTINGS_DIR).toBe(`${values.SETTINGS_ROOT}/services`)
  })

  test('has one address for each app, none of production', () => {
    const production = Object.values(apps)
      .filter((app) => app.host)
      .flatMap((app) => [app.host, ...(app.redirects ?? [])])
    const names = Object.values(apps).map((app) => app.dev)
    for (const name of names)
      expect(name).toMatch(/^dev(-[a-z]+)?\.mts241alikhlash\.sch\.id$/)
    expect(new Set([...production, ...names]).size).toBe(
      production.length + names.length,
    )
  })
})

test('Bun has one version', () => {
  const version = JSON.parse(read('package.json')).packageManager.split('@')[1]
  expect(read('apps/Dockerfile')).toContain(`FROM oven/bun:${version}-alpine@`)
  for (const file of readdirSync(path.join(ROOT, '.github/workflows'))) {
    const workflow = read(`.github/workflows/${file}`)
    expect(workflow.match(/bun-version-file: package\.json/g)?.length).toBe(
      workflow.match(/oven-sh\/setup-bun@/g)?.length,
    )
  }
})

test('Rust has one version', () => {
  const version = read('rust-toolchain.toml').match(/^channel = "(.+)"$/m)?.[1]
  expect(version).toBeString()
  expect(read('services/Dockerfile')).toContain(`-rust-${version}-bookworm@`)
})

test('services give the memory of a password hash back', () => {
  const settings = read('services/Dockerfile')
    .split(/^FROM /m)
    .at(-1)
  expect(settings).toContain('\nENV MALLOC_MMAP_THRESHOLD_=131072\n')
})
