import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { describe, expect, it } from 'vitest'

type Rgb = [number, number, number]

const css = readFileSync(
  fileURLToPath(new URL('./theme.css', import.meta.url)),
  'utf8',
)
const [screen, print] = [
  css.slice(css.indexOf(':root {'), css.indexOf('@media')),
  css.slice(css.indexOf('@media print')),
]

function token(name: string, block = screen): string {
  const value = new RegExp(`--${name}: ([^;]+);`).exec(block)?.[1] ?? ''
  const other = /^var\(--([a-z-]+)\)$/.exec(value)?.[1]
  return other ? token(other) : value
}

const encode = (part: number) =>
  part <= 0.0031308 ? 12.92 * part : 1.055 * part ** (1 / 2.4) - 0.055
const decode = (part: number) =>
  part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4

function rgb(value: string): Rgb {
  const [light, chroma, hue] = value.match(/[\d.]+/g)?.map(Number) ?? []
  const a = chroma * Math.cos((hue * Math.PI) / 180)
  const b = chroma * Math.sin((hue * Math.PI) / 180)
  const l = (light + 0.3963377774 * a + 0.2158037573 * b) ** 3
  const m = (light - 0.1055613458 * a - 0.0638541728 * b) ** 3
  const s = (light - 0.0894841775 * a - 1.291485548 * b) ** 3
  const linear: Rgb = [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ]
  return linear.map((part) => encode(Math.min(1, Math.max(0, part)))) as Rgb
}

function contrast(one: Rgb, two: Rgb): number {
  const [low, high] = [one, two]
    .map((color) => color.map(decode))
    .map(([r, g, b]) => 0.2126 * r + 0.7152 * g + 0.0722 * b)
    .sort((x, y) => x - y)
  return (high + 0.05) / (low + 0.05)
}

const between = (text: string, ground: string, block = screen) =>
  contrast(rgb(token(text, block)), rgb(token(ground, block)))

describe('colours of the theme', () => {
  it.each([
    ['primary-foreground', 'primary'],
    ['table-header-foreground', 'table-header'],
    ['warning-foreground', 'warning'],
    ['secondary-foreground', 'secondary'],
    ['accent-foreground', 'accent'],
    ['foreground', 'table-footer'],
    ['muted-foreground', 'background'],
    ['muted-foreground', 'muted'],
    ['muted-foreground', 'secondary'],
    ['muted-foreground', 'table-stripe-hover'],
  ])('%s can be read on %s', (text, ground) => {
    expect(between(text, ground)).toBeGreaterThanOrEqual(4.5)
  })

  it.each(['success', 'warning', 'info', 'destructive'])(
    '%s has its own thin background, clear and easy to read',
    (status) => {
      expect(between(status, `${status}-soft`)).toBeGreaterThanOrEqual(4.5)
      expect(token(`${status}-soft`)).toMatch(/^oklch\(0\.9/)
    },
  )

  it('fields keep a border that stands out', () => {
    expect(between('input', 'card')).toBeGreaterThanOrEqual(3)
  })

  it('table heads use the main colour, and dark text on paper', () => {
    expect(token('table-header')).toBe(token('primary'))
    expect(rgb(token('table-header', print))[0]).toBeGreaterThan(0.8)
    expect(
      between('table-header-foreground', 'table-header', print),
    ).toBeGreaterThanOrEqual(4.5)
  })
})
