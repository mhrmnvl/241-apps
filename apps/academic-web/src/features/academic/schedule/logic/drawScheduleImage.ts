import {
  CANVAS_COLORS,
  CANVAS_METRICS,
  computeCanvasLayout,
  drawRule,
  fitText,
  rowHeightOf,
} from './drawScheduleCanvas'
import { FREE_PERIOD } from './scheduleSheet'
import type { ScheduleSheet } from './scheduleSheet'

export function drawScheduleImage(sheet: ScheduleSheet): string | null {
  const canvas = document.createElement('canvas')
  const ctx = canvas.getContext('2d')
  if (!ctx) return null

  const m = CANVAS_METRICS
  const c = CANVAS_COLORS
  const layout = computeCanvasLayout(sheet)

  canvas.width = layout.width * m.scale
  canvas.height = layout.height * m.scale
  ctx.scale(m.scale, m.scale)

  ctx.fillStyle = '#ffffff'
  ctx.fillRect(0, 0, layout.width, layout.height)

  ctx.textBaseline = 'alphabetic'
  ctx.textAlign = 'center'
  ctx.fillStyle = c.ink
  ctx.font = `700 ${m.titleSize}px ${c.font}`
  ctx.fillText(sheet.title, layout.width / 2, m.padding + m.titleSize)

  ctx.fillStyle = c.muted
  ctx.font = `400 ${m.subtitleSize}px ${c.font}`
  ctx.fillText(
    sheet.subtitle,
    layout.width / 2,
    m.padding + m.titleSize + 10 + m.subtitleSize,
  )

  ctx.fillStyle = c.headerFill
  ctx.fillRect(
    layout.gridLeft,
    layout.gridTop,
    layout.gridWidth,
    m.headerHeight,
  )

  ctx.fillStyle = c.ink
  ctx.font = `600 12px ${c.font}`
  const col0 = layout.columnX[0] ?? 0
  const col1 = layout.columnX[1] ?? 0
  const col2 = layout.columnX[2] ?? 0
  ctx.fillText('Jam', col0 + m.periodWidth / 2, layout.gridTop + 22)
  ctx.fillText('Waktu', col1 + m.timeWidth / 2, layout.gridTop + 22)
  sheet.dayLabels.forEach((label, i) => {
    const x = layout.columnX[2 + i] ?? 0
    ctx.fillText(label, x + m.dayWidth / 2, layout.gridTop + 22)
  })

  sheet.rows.forEach((row, r) => {
    const top = layout.rowTop[r] ?? 0
    const height = rowHeightOf(row)
    if (row.isInterruption) {
      ctx.fillStyle = c.bandFill
      ctx.fillRect(layout.gridLeft, top, layout.gridWidth, height)
      return
    }
    row.cells.forEach((cell, i) => {
      if (!cell.isInterruption) return
      ctx.fillStyle = c.bandFill
      ctx.fillRect(layout.columnX[2 + i] ?? 0, top, m.dayWidth, height)
    })
  })

  sheet.rows.forEach((row, r) => {
    const top = layout.rowTop[r] ?? 0
    const middle = top + rowHeightOf(row) / 2 + 4

    ctx.fillStyle = row.isInterruption ? c.bandInk : c.ink
    ctx.font = `600 11px ${c.font}`
    ctx.fillText(
      fitText(ctx, row.period, m.periodWidth - 12),
      col0 + m.periodWidth / 2,
      middle,
    )

    ctx.fillStyle = c.muted
    ctx.font = `400 11px ${c.font}`
    ctx.fillText(row.time, col1 + m.timeWidth / 2, middle)

    if (row.spansAllDays) {
      const dayArea = m.dayWidth * sheet.dayLabels.length
      ctx.fillStyle = c.bandInk
      ctx.font = `600 11px ${c.font}`
      ctx.fillText(
        fitText(ctx, row.cells[0]?.title ?? '', dayArea - 12),
        col2 + dayArea / 2,
        middle,
      )
      return
    }

    row.cells.forEach((cell, i) => {
      if (!cell.title) return
      const center = (layout.columnX[2 + i] ?? 0) + m.dayWidth / 2
      if (row.isInterruption || cell.isInterruption) {
        ctx.fillStyle = c.bandInk
        ctx.font = `600 11px ${c.font}`
        ctx.fillText(fitText(ctx, cell.title, m.dayWidth - 12), center, middle)
        return
      }
      const isFree = cell.title === FREE_PERIOD
      ctx.fillStyle = isFree ? c.faint : c.ink
      ctx.font = `${isFree ? 400 : 600} 12px ${c.font}`
      ctx.fillText(
        fitText(ctx, cell.title, m.dayWidth - 12),
        center,
        cell.subtitle ? middle - 4 : middle,
      )
      if (cell.subtitle) {
        ctx.fillStyle = c.muted
        ctx.font = `400 10px ${c.font}`
        ctx.fillText(
          fitText(ctx, cell.subtitle, m.dayWidth - 12),
          center,
          middle + 11,
        )
      }
    })
  })

  ctx.strokeStyle = c.line
  ctx.lineWidth = 1
  drawRule(
    ctx,
    layout.gridLeft,
    layout.gridTop + m.headerHeight,
    layout.gridLeft + layout.gridWidth,
    layout.gridTop + m.headerHeight,
  )
  sheet.rows.forEach((row, r) => {
    const bottom = (layout.rowTop[r] ?? 0) + rowHeightOf(row)
    drawRule(
      ctx,
      layout.gridLeft,
      bottom,
      layout.gridLeft + layout.gridWidth,
      bottom,
    )
  })
  drawRule(ctx, col1, layout.gridTop, col1, layout.gridBottom)
  drawRule(ctx, col2, layout.gridTop, col2, layout.gridBottom)

  for (let i = 1; i < sheet.dayLabels.length; i += 1) {
    const x = layout.columnX[2 + i] ?? 0
    drawRule(ctx, x, layout.gridTop, x, layout.gridTop + m.headerHeight)
    sheet.rows.forEach((row, r) => {
      if (row.spansAllDays) return
      const top = layout.rowTop[r] ?? 0
      drawRule(ctx, x, top, x, top + rowHeightOf(row))
    })
  }

  ctx.strokeRect(
    layout.gridLeft + 0.5,
    layout.gridTop + 0.5,
    layout.gridWidth - 1,
    layout.gridBottom - layout.gridTop - 1,
  )
  return canvas.toDataURL('image/png')
}
