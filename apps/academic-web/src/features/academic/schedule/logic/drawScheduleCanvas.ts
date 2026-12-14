import type { ScheduleSheet, SheetRow } from './scheduleSheet'

export const CANVAS_METRICS = {
  scale: 2,
  padding: 24,
  titleSize: 20,
  subtitleSize: 13,
  headerHeight: 34,
  rowHeight: 46,
  interruptionHeight: 30,
  periodWidth: 96,
  timeWidth: 104,
  dayWidth: 150,
} as const

export const CANVAS_COLORS = {
  ink: '#0f172a',
  muted: '#64748b',
  line: '#cbd5e1',
  headerFill: '#f1f5f9',
  bandFill: '#fef3c7',
  bandInk: '#92400e',
  faint: '#cbd5e1',
  font: "'Inter', ui-sans-serif, system-ui, sans-serif",
} as const

export function rowHeightOf(row: SheetRow): number {
  return row.isInterruption
    ? CANVAS_METRICS.interruptionHeight
    : CANVAS_METRICS.rowHeight
}

export function computeCanvasLayout(sheet: ScheduleSheet) {
  const m = CANVAS_METRICS
  const gridTop = m.padding + m.titleSize + 10 + m.subtitleSize + 18
  const width =
    m.padding * 2 +
    m.periodWidth +
    m.timeWidth +
    m.dayWidth * sheet.dayLabels.length
  const gridWidth = width - m.padding * 2

  const rowTop: number[] = []
  let y = gridTop + m.headerHeight
  for (const row of sheet.rows) {
    rowTop.push(y)
    y += rowHeightOf(row)
  }

  const columnX = [
    m.padding,
    m.padding + m.periodWidth,
    ...sheet.dayLabels.map(
      (_, i) => m.padding + m.periodWidth + m.timeWidth + m.dayWidth * i,
    ),
  ]

  return {
    width,
    height: y + m.padding,
    gridLeft: m.padding,
    gridTop,
    gridWidth,
    gridBottom: y,
    rowTop,
    columnX,
  }
}

export function fitText(
  ctx: CanvasRenderingContext2D,
  text: string,
  maxWidth: number,
): string {
  if (ctx.measureText(text).width <= maxWidth) return text
  let cut = text
  while (cut.length > 1 && ctx.measureText(`${cut}…`).width > maxWidth) {
    cut = cut.slice(0, -1)
  }
  return `${cut}…`
}

export function drawRule(
  ctx: CanvasRenderingContext2D,
  x1: number,
  y1: number,
  x2: number,
  y2: number,
) {
  ctx.beginPath()
  ctx.moveTo(x1 + 0.5, y1 + 0.5)
  ctx.lineTo(x2 + 0.5, y2 + 0.5)
  ctx.stroke()
}
