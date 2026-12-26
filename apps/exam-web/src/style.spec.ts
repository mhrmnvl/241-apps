import { readdirSync, readFileSync } from 'node:fs'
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

it('serves only fonts with an open licence, from the app itself', () => {
  const fontDir = path.resolve(rootDir, 'src/assets/fonts')
  const raw = readFileSync(stylePath, 'utf8')
  const files = [...raw.matchAll(/assets\/fonts\/([^']+)/g)].map(([, f]) => f)

  expect(files).toEqual(['league-gothic-condensed.woff2'])
  expect(readdirSync(fontDir).sort()).toEqual(['OFL.txt', ...files])
  expect(readFileSync(path.join(fontDir, 'OFL.txt'), 'utf8')).toContain(
    'League Gothic Project Authors',
  )
  expect(raw).not.toMatch(/https?:\/\/fonts\.(googleapis|gstatic)\.com/i)
})

it('keeps font programs out of the drawings of the exam cards', () => {
  for (const name of ['exam-card', 'exam-seat']) {
    const drawing = readFileSync(
      path.resolve(rootDir, `src/features/exam-room/assets/${name}.svg`),
      'utf8',
    )
    expect(drawing).toContain('id="school-name"')
    expect(drawing).not.toMatch(/<font|<glyph|font-family/)
  }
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
