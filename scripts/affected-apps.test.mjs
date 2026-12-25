import { describe, expect, test } from 'bun:test'
import { mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import path from 'node:path'
import { affectedApps } from './affected-apps.mjs'

const all = ['library-web', 'employee-web']
const sorted = ['employee-web', 'library-web']
const script = path.join(import.meta.dir, 'affected-apps.mjs')

async function cli(input, args = [], apps = ['employee-web', 'new-web']) {
  const cwd = await mkdtemp(path.join(tmpdir(), 'affected-'))
  for (const app of [...apps, 'not-an-app']) {
    await mkdir(path.join(cwd, 'apps', app), { recursive: true })
    await writeFile(path.join(cwd, 'apps', app, 'package.json'), '{}')
  }
  await mkdir(path.join(cwd, 'apps', 'old-web', 'node_modules'), {
    recursive: true,
  })
  const child = Bun.spawn(['bun', script, ...args], {
    cwd,
    stdin: new Blob([input]),
  })
  const output = await new Response(child.stdout).text()
  await rm(cwd, { recursive: true })
  return JSON.parse(output)
}

describe('affectedApps', () => {
  test('returns only the app that changed', () => {
    expect(affectedApps(['apps/employee-web/src/x.ts'], all)).toEqual([
      'employee-web',
    ])
  })

  test.each([
    'packages/ui/a.vue',
    'contracts/employee/openapi.json',
    'package.json',
    'bun.lock',
    'bunfig.toml',
    '.prettierrc',
    '.prettierignore',
    'scripts/check-no-comments.mjs',
    '.github/workflows/validate.yml',
  ])('returns every app when %s changes', (file) => {
    expect(affectedApps([file], all)).toEqual(sorted)
  })

  test('ignores backend changes and unknown apps', () => {
    const changed = [
      'services/employee-service/src/a.rs',
      'apps/removed-web/x',
      'apps/employee-web-old/x',
      'services/employee-service/package.json',
      '',
    ]
    expect(affectedApps(changed, all)).toEqual([])
  })

  test('handles spaces in names', () => {
    expect(affectedApps(['apps/employee-web/a b.ts'], all)).toEqual([
      'employee-web',
    ])
  })

  test('returns sorted unique names', () => {
    const changed = [
      'apps/library-web/a',
      'apps/employee-web/b',
      'apps/employee-web/c',
    ]
    expect(affectedApps(changed, all)).toEqual(sorted)
  })
})

describe('affected-apps CLI', () => {
  test('discovers apps on disk', async () => {
    expect(await cli('apps/new-web/x\0')).toEqual(['new-web'])
  })

  test('reads names with quotes, backslashes and line breaks', async () => {
    const names = ['apps/employee-web/say "hi".ts', 'apps/new-web/a\\b\nc.ts']
    expect(await cli(`${names.join('\0')}\0`)).toEqual([
      'employee-web',
      'new-web',
    ])
    expect(await cli('docs/a\napps/employee-web/b.md\0')).toEqual([])
  })

  test('ignores a leftover directory without package.json', async () => {
    expect(await cli('apps/old-web/x\0')).toEqual([])
  })

  test('prints an empty array when nothing is affected', async () => {
    expect(await cli('')).toEqual([])
  })

  test('prints every app with --all', async () => {
    expect(await cli('', ['--all'])).toEqual(['employee-web', 'new-web'])
  })
})
