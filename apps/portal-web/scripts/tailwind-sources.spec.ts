import { readFileSync } from 'node:fs'
import path from 'node:path'
import { expect, it } from 'vitest'
import { build } from 'vite'

const rootDir = path.resolve(import.meta.dirname, '..')
const stylePath = path.resolve(rootDir, 'src/style.css')
const indexHtmlPath = path.resolve(rootDir, 'index.html')

async function buildCss(): Promise<string> {
  const result = await build({
    logLevel: 'silent',
    build: {
      write: false,
      cssMinify: false,
      rolldownOptions: {
        input: stylePath,
      },
    },
  })
  const outputs = Array.isArray(result) ? result : [result]
  return outputs
    .flatMap((output) => ('output' in output ? output.output : []))
    .filter(
      (asset) => asset.type === 'asset' && asset.fileName.endsWith('.css'),
    )
    .map((asset) => (asset.type === 'asset' ? String(asset.source) : ''))
    .join('\n')
}

it('declares @source directives for ui, platform, and web-shared', () => {
  const raw = readFileSync(stylePath, 'utf8')
  expect(raw).toContain("@source '../node_modules/@mts241alikhlash/ui/src'")
  expect(raw).toContain(
    "@source '../node_modules/@mts241alikhlash/platform/src'",
  )
  expect(raw).toContain(
    "@source '../node_modules/@mts241alikhlash/web-shared/src'",
  )
})

it('preserves speckit meta injection markers verbatim in index.html', () => {
  const html = readFileSync(indexHtmlPath, 'utf8')
  const startIndex = html.indexOf('<!-- speckit:meta:start -->')
  const endIndex = html.indexOf('<!-- speckit:meta:end -->')
  expect(startIndex).toBeGreaterThan(-1)
  expect(endIndex).toBeGreaterThan(startIndex)
  expect(html.slice(startIndex, endIndex)).toContain('<title>')
})

it('generates shared sidebar width utilities for expanded and collapsed states', async () => {
  const css = await buildCss()
  expect(css).toContain('width: var(--sidebar-width)')
  expect(css).toContain('width: var(--sidebar-width-icon)')
}, 30_000)
