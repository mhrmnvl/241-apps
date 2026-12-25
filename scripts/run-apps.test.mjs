import { afterEach, describe, expect, test } from 'bun:test'
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { runPool } from './run-apps.mjs'

const script = path.join(import.meta.dir, 'run-apps.mjs')
const roots = []

afterEach(async () => {
  for (const root of roots.splice(0))
    await rm(root, { recursive: true, force: true })
})

function git(cwd, ...args) {
  const result = Bun.spawnSync(
    ['git', '-c', 'user.name=t', '-c', 'user.email=t@t.invalid', ...args],
    { cwd },
  )
  if (result.exitCode !== 0) throw new Error(result.stderr.toString())
}

async function put(root, file, content) {
  await mkdir(path.dirname(path.join(root, file)), { recursive: true })
  await writeFile(path.join(root, file), content)
}

async function repo(apps) {
  const root = await mkdtemp(path.join(tmpdir(), 'run-apps-'))
  roots.push(root)
  await put(root, '.gitignore', 'log\n')
  await put(root, 'packages/ui/a.ts', 'a')
  for (const [app, validate] of Object.entries(apps)) {
    await put(
      root,
      `apps/${app}/package.json`,
      JSON.stringify({ name: app, scripts: { validate } }),
    )
    await put(root, `apps/${app}/x.ts`, 'x')
  }
  git(root, 'init', '-q', '-b', 'dev')
  git(root, 'add', '-A')
  git(root, 'commit', '-qm', 'base')
  return root
}

async function run(root, args = [], env = {}) {
  const child = Bun.spawn(['bun', script, 'validate', ...args], {
    cwd: root,
    env: { ...process.env, FE_APPS_CONCURRENCY: '', ...env },
    stdout: 'pipe',
    stderr: 'pipe',
  })
  const [stdout, stderr, code] = await Promise.all([
    new Response(child.stdout).text(),
    new Response(child.stderr).text(),
    child.exited,
  ])
  return { stdout, stderr, code }
}

const mark = 'echo s >> ../../log; sleep 0.4; echo e >> ../../log'

async function peak(root) {
  let running = 0
  let highest = 0
  for (const line of (await readFile(path.join(root, 'log'), 'utf8')).split(
    '\n',
  )) {
    running += line === 's' ? 1 : line === 'e' ? -1 : 0
    highest = Math.max(highest, running)
  }
  return highest
}

const three = { 'a-web': mark, 'b-web': mark, 'c-web': mark }

describe('runPool', () => {
  test('never overlaps more than the limit and keeps order', async () => {
    let running = 0
    let highest = 0
    const tasks = [0, 1, 2, 3, 4].map((code) => async () => {
      highest = Math.max(highest, ++running)
      await Bun.sleep(10)
      running--
      return code
    })
    expect(await runPool(tasks, 2)).toEqual([0, 1, 2, 3, 4])
    expect(highest).toBe(2)
  })

  test('counts a rejected task as a failure and finishes the rest', async () => {
    const tasks = [() => Promise.reject(new Error('x')), async () => 0]
    expect(await runPool(tasks, 1)).toEqual([1, 0])
  })
})

describe('run-apps CLI', () => {
  test('runs two apps at a time by default', async () => {
    const root = await repo(three)
    expect((await run(root)).code).toBe(0)
    expect(await peak(root)).toBe(2)
  })

  test('takes the limit from FE_APPS_CONCURRENCY', async () => {
    const root = await repo(three)
    await run(root, [], { FE_APPS_CONCURRENCY: '3' })
    expect(await peak(root)).toBe(3)
  })

  test.each(['0', '-1', '1.5', '2x', 'many'])(
    'refuses FE_APPS_CONCURRENCY=%s without running anything',
    async (value) => {
      const root = await repo({ 'a-web': 'echo ran' })
      const result = await run(root, [], { FE_APPS_CONCURRENCY: value })
      expect(result.code).toBe(1)
      expect(result.stderr).toContain('FE_APPS_CONCURRENCY')
      expect(result.stderr).toContain(value)
      expect(result.stdout).not.toContain('ran')
    },
  )

  test('exits 1 after every app has finished when one fails', async () => {
    const root = await repo({
      'a-web': 'echo broken >&2; exit 3',
      'b-web': 'sleep 0.3; echo done-b',
      'c-web': 'echo done-c',
    })
    const result = await run(root)
    expect(result.code).toBe(1)
    expect(result.stdout).toContain('[b-web] done-b')
    expect(result.stdout).toContain('[c-web] done-c')
    expect(result.stderr).toContain('[a-web] broken')
    expect(result.stdout).toMatch(/FAIL\s+a-web/)
    expect(result.stdout).toMatch(/PASS\s+c-web/)
  })

  test('counts an app killed by a signal as a failure', async () => {
    const root = await repo({ 'a-web': 'kill -9 $$' })
    const result = await run(root)
    expect(result.code).toBe(1)
    expect(result.stdout).toMatch(/FAIL\s+a-web/)
  })

  test('runs only the named apps and rejects unknown names', async () => {
    const root = await repo({ 'a-web': 'echo A', 'b-web': 'echo B' })
    expect((await run(root, ['b-web'])).stdout).not.toContain('a-web')
    expect((await run(root, ['nope-web'])).code).toBe(1)
  })

  test('--changed runs only the modified app', async () => {
    const root = await repo({
      'a-web': 'echo A',
      'employee-web': 'echo EMPLOYEE',
    })
    await put(root, 'apps/employee-web/x.ts', 'changed')
    const result = await run(root, ['--changed'])
    expect(result.stdout).toContain('[employee-web] EMPLOYEE')
    expect(result.stdout).not.toContain('a-web')
  })

  test('--changed includes commits since dev and untracked files', async () => {
    const root = await repo({
      'a-web': 'echo A',
      'b-web': 'echo B',
      'c-web': 'echo C',
    })
    git(root, 'switch', '-qc', 'work')
    git(root, 'mv', 'apps/a-web/x.ts', 'apps/b-web/moved.ts')
    git(root, 'commit', '-qm', 'move')
    await put(root, 'apps/c-web/new.ts', 'n')
    const { stdout } = await run(root, ['--changed'])
    for (const app of ['a-web', 'b-web', 'c-web'])
      expect(stdout).toMatch(new RegExp(`PASS\\s+${app}`))
  })

  test.each(['say "hi".ts', 'back\\slash.ts', 'é.ts', ' lead.ts'])(
    '--changed finds a changed file named %s',
    async (name) => {
      const root = await repo({
        'a-web': 'echo A',
        'employee-web': 'echo EMPLOYEE',
      })
      await put(root, `apps/employee-web/${name}`, 'n')
      expect((await run(root, ['--changed'])).stdout).toContain(
        '[employee-web] EMPLOYEE',
      )
    },
  )

  test('--changed runs every app when a shared package changed', async () => {
    const root = await repo({ 'a-web': 'echo A', 'b-web': 'echo B' })
    await put(root, 'packages/ui/a.ts', 'changed')
    const { stdout } = await run(root, ['--changed'])
    expect(stdout).toContain('[a-web] A')
    expect(stdout).toContain('[b-web] B')
  })

  test('--changed succeeds with nothing to run', async () => {
    const root = await repo({ 'a-web': 'exit 1' })
    expect((await run(root, ['--changed'])).code).toBe(0)
  })

  test('--changed fails when dev cannot be compared', async () => {
    const root = await repo({ 'a-web': 'echo A' })
    git(root, 'branch', '-m', 'dev', 'other')
    expect((await run(root, ['--changed'])).code).toBe(1)
  })
})
