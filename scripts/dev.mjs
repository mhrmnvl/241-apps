#!/usr/bin/env bun
import { SQL } from 'bun'
import { randomBytes } from 'node:crypto'
import { appendFileSync, existsSync, readFileSync } from 'node:fs'
import { parseEnv } from 'node:util'
import {
  APP_SERVICES,
  SERVICE_ROUTES,
} from '../packages/vite-config/service-routes.js'
import { forward } from './run-apps.mjs'

const LOGIN_APP = 'account'
const SECRETS_FILE = '.env.dev'
const SECRETS = [
  'JWT_SECRET',
  'PROVISIONING_SERVICE_TOKEN',
  'SEED_ADMIN_PASSWORD',
]
const BUILD_FOLDER = process.env.CARGO_TARGET_DIR ?? 'target'
const LOCAL_HOSTS = ['127.0.0.1', 'localhost']

function readEnv(file) {
  return existsSync(file) ? parseEnv(readFileSync(file, 'utf8')) : {}
}

export function selectApps(names) {
  const unknown = names.filter((name) => !Object.hasOwn(APP_SERVICES, name))
  if (names.length === 0 || unknown.length > 0)
    throw new Error(
      `usage: bun run dev <app...>\napps: ${Object.keys(APP_SERVICES).join(', ')}`,
    )
  return [...new Set([...names, LOGIN_APP])]
}

export function neededServices(apps, settingsOf) {
  const needed = new Set(apps.flatMap((app) => APP_SERVICES[app].services))
  for (const service of needed) {
    for (const [name, value] of Object.entries(settingsOf(service))) {
      const called = name.match(/^([A-Z]+)_SERVICE_URL$/)?.[1].toLowerCase()
      if (value && Object.hasOwn(SERVICE_ROUTES, called)) needed.add(called)
    }
  }
  return [...needed]
}

export function withSecrets(settings, secrets) {
  return Object.fromEntries(
    Object.entries(settings).map(([name, value]) => [
      name,
      value || secrets[name] || value,
    ]),
  )
}

export function localDatabase(url) {
  const database = new URL(url)
  if (!LOCAL_HOSTS.includes(database.hostname))
    throw new Error(`${database.hostname} is not a local database`)
  const name = database.pathname.slice(1)
  database.pathname = '/postgres'
  return { name, server: database.href }
}

function serviceSettings(service) {
  const folder = `services/${service}-service`
  return { ...readEnv(`${folder}/.env.example`), ...readEnv(`${folder}/.env`) }
}

function savedSecrets() {
  const saved = readEnv(SECRETS_FILE)
  for (const name of SECRETS.filter((name) => !saved[name])) {
    saved[name] = randomBytes(32).toString('hex')
    appendFileSync(SECRETS_FILE, `${name}=${saved[name]}\n`, { mode: 0o600 })
  }
  return saved
}

async function createDatabase(url) {
  const { name, server } = localDatabase(url)
  const sql = new SQL(server)
  const [found] = await sql`SELECT 1 FROM pg_database WHERE datname = ${name}`
  if (!found) await sql`CREATE DATABASE ${sql(name)}`
  await sql.close()
}

function start(name, command, env, cwd) {
  const child = Bun.spawn(command, {
    cwd,
    env: { ...process.env, ...env },
    stdout: 'pipe',
    stderr: 'pipe',
  })
  forward(child.stdout, `[${name}] `, console.log)
  forward(child.stderr, `[${name}] `, console.error)
  return child
}

function serviceCommand(service, ...args) {
  return [`${BUILD_FOLDER}/debug/${service}-service`, ...args]
}

async function finish(name, command, env) {
  const code = await start(name, command, env).exited
  if (code !== 0) throw new Error(`${name} stopped with code ${code}`)
}

async function prepare(service, env) {
  await createDatabase(env.DATABASE_URL)
  await finish(service, serviceCommand(service, '--migrate'), env)
  if (service === 'identity')
    await finish(service, serviceCommand(service, '--seed-admin'), env)
}

async function runTogether(children) {
  const stop = () => children.forEach((child) => child.kill())
  process.on('SIGINT', stop)
  process.on('SIGTERM', stop)
  await Promise.race(children.map((child) => child.exited))
  stop()
  await Promise.all(children.map((child) => child.exited))
}

async function main(names) {
  const apps = selectApps(names)
  const services = neededServices(apps, serviceSettings)
  const secrets = savedSecrets()
  const environments = new Map(
    services.map((service) => [
      service,
      withSecrets(serviceSettings(service), secrets),
    ]),
  )
  const packages = services.flatMap((service) => ['-p', `${service}-service`])
  await finish('build', ['cargo', 'build', '--bins', ...packages])
  for (const [service, env] of environments) await prepare(service, env)
  const children = [
    ...services.map((service) =>
      start(service, serviceCommand(service), environments.get(service)),
    ),
    ...apps.map((app) =>
      start(`${app}-web`, ['node_modules/.bin/vite'], {}, `apps/${app}-web`),
    ),
  ]
  for (const app of apps)
    console.log(`${app}: http://localhost:${APP_SERVICES[app].port}`)
  console.log(
    `user name: admin, password: SEED_ADMIN_PASSWORD in ${SECRETS_FILE}`,
  )
  await runTogether(children)
}

if (import.meta.main) {
  await main(process.argv.slice(2)).catch((error) => {
    console.error(error.message)
    process.exitCode = 1
  })
}
