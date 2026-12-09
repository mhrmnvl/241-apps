import { existsSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { expect, it } from 'vitest'
import { build } from 'vite'

const rootDir = path.resolve(import.meta.dirname, '..')
const stylePath = path.resolve(rootDir, 'src/style.css')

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

it('declares local @font-face rules for Amiri without external CDN URLs', () => {
  const raw = readFileSync(stylePath, 'utf8')
  expect(raw).toContain('@font-face')
  expect(raw).toContain("font-family: 'Amiri'")
  expect(raw).toContain("url('/fonts/Amiri-Regular.woff2')")
  expect(raw).toContain("url('/fonts/Amiri-Bold.woff2')")
  expect(raw).not.toMatch(/https?:\/\/fonts\.(googleapis|gstatic)\.com/i)
  expect(
    existsSync(path.resolve(rootDir, 'public/fonts/Amiri-Regular.woff2')),
  ).toBe(true)
  expect(
    existsSync(path.resolve(rootDir, 'public/fonts/Amiri-Bold.woff2')),
  ).toBe(true)
})

it('generates shared sidebar width utilities for expanded and collapsed states', async () => {
  const css = await buildCss()
  expect(css).toContain('width: var(--sidebar-width)')
  expect(css).toContain('width: var(--sidebar-width-icon)')
}, 30_000)

it('compiles Amiri @font-face and @media print A4 rules into built CSS', async () => {
  const css = await buildCss()
  expect(css).toContain('@font-face')
  expect(css).toContain('Amiri')
  expect(css).toContain('@media print')
  expect(css).toContain('@page')
  expect(css).toContain('.no-print')
  expect(css).toContain('.letter-appendix')
  expect(css).toMatch(/background:\s*#fff/i)
}, 30_000)
