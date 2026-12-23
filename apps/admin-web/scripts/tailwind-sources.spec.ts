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

it('generates shared sidebar width utilities for expanded and collapsed states', async () => {
  const css = await buildCss()
  expect(css).toContain('width: var(--sidebar-width)')
  expect(css).toContain('width: var(--sidebar-width-icon)')
}, 30_000)
