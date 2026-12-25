import type { OfflineRosterRow } from '../types'
import { parseScore, pastedColumn } from '../utils/score'

const NUMBER_LINE = /^-?\d+([.,]\d+)?$/
const HEADER_LINE = /^(score|nilai|skor)$/i
const NAMED_LIMIT = 5

function namesOf(list: OfflineRosterRow[]): string {
  const names = list.map((item) => item.name ?? item.participantNumber ?? '-')
  const shown = names.slice(0, NAMED_LIMIT).join(', ')
  return names.length > NAMED_LIMIT
    ? `${shown} dan ${names.length - NAMED_LIMIT} lainnya`
    : shown
}

export function applyPastedScores(options: {
  rows: OfflineRosterRow[]
  studentId: string
  text: string
  maxScore: number
  setScore: (studentId: string, text: string) => void
  commit: (studentId: string) => void
}): string {
  const column = pastedColumn(options.text)
  if (!column.ok) return column.error
  const lines = [...column.lines]
  while (lines.length > 0 && HEADER_LINE.test(lines[0])) lines.shift()
  const start = Math.max(
    options.rows.findIndex((item) => item.studentId === options.studentId),
    0,
  )
  let applied = 0
  let overflow = 0
  let textLines = 0
  const invalid: OfflineRosterRow[] = []
  const withoutNumber: OfflineRosterRow[] = []
  const onAbsent: OfflineRosterRow[] = []
  lines.forEach((line, index) => {
    const target = options.rows[start + index]
    const numeric = NUMBER_LINE.test(line)
    if (target === undefined) {
      if (numeric) overflow += 1
    } else if (target.status === 'ABSENT') {
      if (numeric) onAbsent.push(target)
    } else if (!numeric) {
      if (line !== '') textLines += 1
      withoutNumber.push(target)
    } else {
      options.setScore(target.studentId, line)
      if (parseScore(line, options.maxScore).ok) applied += 1
      else invalid.push(target)
      options.commit(target.studentId)
    }
  })
  const parts = [`${applied} nilai ditempel.`]
  if (invalid.length > 0) {
    parts.push(`${invalid.length} nilai tidak valid pada: ${namesOf(invalid)}.`)
  }
  if (textLines > 0) {
    parts.push(
      `${withoutNumber.length} baris tanpa angka dilewati: ${namesOf(withoutNumber)}.`,
    )
  } else if (withoutNumber.length > 0) {
    parts.push(`${withoutNumber.length} baris kosong dilewati.`)
  }
  if (onAbsent.length > 0) {
    parts.push(
      `${onAbsent.length} nilai jatuh pada siswa tidak hadir dan dilewati: ${namesOf(onAbsent)}.`,
    )
  }
  if (overflow > 0) {
    parts.push(`${overflow} nilai melebihi jumlah siswa tidak dipakai.`)
  }
  return parts.join(' ')
}
