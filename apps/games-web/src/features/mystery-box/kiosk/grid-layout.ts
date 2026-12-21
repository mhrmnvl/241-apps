export interface GiftTheme {
  image: string
  card: string
  glow: string
  badge: string
}

const GIFT_THEMES: readonly [GiftTheme, ...GiftTheme[]] = [
  {
    image: '/game-art/gift-box-blue.webp',
    card: 'border-sky-400/25 bg-slate-900/65 hover:border-sky-300/75 hover:bg-slate-900/85 shadow-lg shadow-sky-950/50',
    glow: 'bg-sky-400/25',
    badge: 'border-sky-200/90 bg-slate-950/85 text-white',
  },
  {
    image: '/game-art/gift-box-red.webp',
    card: 'border-rose-400/25 bg-slate-900/65 hover:border-rose-300/75 hover:bg-slate-900/85 shadow-lg shadow-rose-950/50',
    glow: 'bg-rose-500/25',
    badge: 'border-rose-200/90 bg-slate-950/85 text-white',
  },
  {
    image: '/game-art/gift-box-green.webp',
    card: 'border-emerald-400/25 bg-slate-900/65 hover:border-emerald-300/75 hover:bg-slate-900/85 shadow-lg shadow-emerald-950/50',
    glow: 'bg-emerald-400/25',
    badge: 'border-emerald-200/90 bg-slate-950/85 text-white',
  },
  {
    image: '/game-art/gift-box-amber.webp',
    card: 'border-amber-400/25 bg-slate-900/65 hover:border-amber-300/75 hover:bg-slate-900/85 shadow-lg shadow-amber-950/50',
    glow: 'bg-amber-400/25',
    badge: 'border-amber-200/90 bg-slate-950/85 text-white',
  },
  {
    image: '/game-art/gift-box-purple.webp',
    card: 'border-violet-400/25 bg-slate-900/65 hover:border-violet-300/75 hover:bg-slate-900/85 shadow-lg shadow-violet-950/50',
    glow: 'bg-violet-500/25',
    badge: 'border-violet-200/90 bg-slate-950/85 text-white',
  },
]

export function pickGiftTheme(boxNumber: number, cols: number): GiftTheme {
  const idx = boxNumber - 1
  const row = Math.floor(idx / Math.max(1, cols))
  const shift = cols % GIFT_THEMES.length === 0 ? 2 : 0
  return GIFT_THEMES[(idx + row * shift) % GIFT_THEMES.length] ?? GIFT_THEMES[0]
}

export interface BoxGridLayout {
  cols: number
  rows: number
  gap: number
  cellSize: number
  artPx: number
  fontPx: number
  iconPx: number
  badgePadX: number
  badgePadY: number
  showGlow: boolean
  showHoverTag: boolean
  showResolvedLabel: boolean
}

function pickGap(count: number): number {
  if (count <= 16) return 12
  if (count <= 36) return 8
  if (count <= 80) return 6
  if (count <= 160) return 4
  return 3
}

export function computeBoxGridLayout(
  count: number,
  width: number,
  height: number,
): BoxGridLayout {
  const n = Math.max(1, Math.floor(count))
  const w = Math.max(240, width)
  const h = Math.max(180, height)
  const gap = pickGap(n)

  let bestCols = 1
  let bestRows = n
  let bestSize = -1
  let bestWaste = Number.POSITIVE_INFINITY

  for (let cols = 1; cols <= n; cols += 1) {
    const rows = Math.ceil(n / cols)
    const cellW = (w - gap * (cols - 1)) / cols
    const cellH = (h - gap * (rows - 1)) / rows
    const size = Math.min(cellW, cellH)
    const waste = cols * rows - n
    if (
      size > bestSize + 0.5 ||
      (Math.abs(size - bestSize) <= 0.5 && waste < bestWaste)
    ) {
      bestSize = size
      bestCols = cols
      bestRows = rows
      bestWaste = waste
    }
  }

  const cellSize = Math.max(16, bestSize)
  const padPx = cellSize >= 120 ? 8 : cellSize >= 72 ? 4 : 2
  const artPx = Math.round(Math.max(16, Math.min(260, cellSize - padPx * 2)))
  const fontScale = n >= 100 ? 0.22 : 0.26
  const fontPx = Math.round(Math.max(10, Math.min(44, cellSize * fontScale)))
  const iconPx = Math.round(Math.max(16, Math.min(46, cellSize * 0.34)))
  const badgePadX = cellSize >= 120 ? 10 : cellSize >= 72 ? 6 : 4
  const badgePadY = cellSize >= 120 ? 2 : cellSize >= 72 ? 1 : 0

  return {
    cols: bestCols,
    rows: bestRows,
    gap,
    cellSize,
    artPx,
    fontPx,
    iconPx,
    badgePadX,
    badgePadY,
    showGlow: n <= 36 && cellSize >= 96,
    showHoverTag: cellSize >= 120,
    showResolvedLabel: cellSize >= 84,
  }
}
