// @vitest-environment happy-dom
import { afterEach, describe, expect, it } from 'vitest'
import {
  PRINT_SERIF_FONT_FACE_CSS,
  PRINT_SERIF_FONT_FAMILY,
  installPrintFont,
} from './printFont'

afterEach(() => {
  document.head.innerHTML = ''
})

describe('print serif font', () => {
  it('leads the stack with the bundled TeX Gyre Pagella', () => {
    expect(PRINT_SERIF_FONT_FAMILY.startsWith("'TeX Gyre Pagella'")).toBe(true)
    expect(PRINT_SERIF_FONT_FAMILY.endsWith('serif')).toBe(true)
  })

  it('declares all four Pagella faces from bundled files', () => {
    const faces = PRINT_SERIF_FONT_FACE_CSS.match(/@font-face/g) ?? []
    expect(faces).toHaveLength(4)
    for (const name of ['Regular', 'Bold', 'Italic', 'BoldItalic']) {
      expect(PRINT_SERIF_FONT_FACE_CSS).toContain(`TeXGyrePagella-${name}`)
    }
    expect(PRINT_SERIF_FONT_FACE_CSS).toContain('font-weight: 700')
    expect(PRINT_SERIF_FONT_FACE_CSS).toContain('font-style: italic')
  })

  it('recentres the glyphs vertically inside their line box', () => {
    const overrides =
      PRINT_SERIF_FONT_FACE_CSS.match(
        /ascent-override: 80%;\s*descent-override: 20%;\s*line-gap-override: 0%;/g,
      ) ?? []
    expect(overrides).toHaveLength(4)
  })

  it('exposes the stack as a CSS variable for stylesheets', () => {
    expect(PRINT_SERIF_FONT_FACE_CSS).toContain(
      `--print-serif-font: ${PRINT_SERIF_FONT_FAMILY};`,
    )
  })

  it('installs the font once per document', () => {
    installPrintFont(document)
    installPrintFont(document)

    const styles = document.head.querySelectorAll('style[data-print-font]')
    expect(styles).toHaveLength(1)
    expect(styles[0]?.textContent).toBe(PRINT_SERIF_FONT_FACE_CSS)
  })
})
