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

it('declares local @font-face rules for Tusker Grotesk, Ruberoid, and Trajan Pro', () => {
  const raw = readFileSync(stylePath, 'utf8')
  expect(raw).toContain('@font-face')
  expect(raw).toContain("font-family: 'Tusker Grotesk'")
  expect(raw).toContain("font-family: 'Ruberoid'")
  expect(raw).toContain("font-family: 'Trajan Pro'")
  expect(raw).not.toMatch(/https?:\/\/fonts\.(googleapis|gstatic)\.com/i)
  expect(
    existsSync(
      path.resolve(rootDir, 'src/assets/fonts/TuskerGrotesk-3600Semibold.otf'),
    ),
  ).toBe(true)
  expect(
    existsSync(
      path.resolve(rootDir, 'src/assets/fonts/Ruberoid-ExtraBold.ttf'),
    ),
  ).toBe(true)
  expect(
    existsSync(path.resolve(rootDir, 'src/assets/fonts/TrajanPro-Regular.ttf')),
  ).toBe(true)
})

it('generates shared sidebar width utilities for expanded and collapsed states', async () => {
  const css = await buildCss()
  expect(css).toContain('width: var(--sidebar-width)')
  expect(css).toContain('width: var(--sidebar-width-icon)')
}, 30_000)

it('compiles @font-face and @media print A4 rules into built CSS', async () => {
  const css = await buildCss()
  expect(css).toContain('@font-face')
  expect(css).toContain('@media print')
  expect(css).toContain('@page')
  expect(css).toContain('.printing-cards')
  expect(css).toContain('.printing-report')
  expect(css).toContain('.printing-sheet')
  expect(css).toContain('.printing-stack')
  expect(css).toContain('92mm')
  expect(css).toContain('58.1mm')
}, 30_000)
