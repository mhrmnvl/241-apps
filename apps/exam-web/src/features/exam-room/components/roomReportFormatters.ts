import { formatPrintTime } from '@/features/exam-shared/printFormat'
import type { RoomReport } from '../types'

const numberWords = [
  'nol',
  'satu',
  'dua',
  'tiga',
  'empat',
  'lima',
  'enam',
  'tujuh',
  'delapan',
  'sembilan',
]

export const spellNumber = (n: number): string => {
  if (n < 10) return numberWords[n]
  if (n === 10) return 'sepuluh'
  if (n === 11) return 'sebelas'
  if (n < 20) return `${numberWords[n - 10]} belas`
  if (n < 100) {
    const rest = n % 10
    return `${numberWords[Math.floor(n / 10)]} puluh${rest ? ` ${numberWords[rest]}` : ''}`
  }
  if (n < 200) return `seratus${n > 100 ? ` ${spellNumber(n - 100)}` : ''}`
  if (n < 1000) {
    const rest = n % 100
    return `${numberWords[Math.floor(n / 100)]} ratus${rest ? ` ${spellNumber(rest)}` : ''}`
  }
  if (n < 2000) return `seribu${n > 1000 ? ` ${spellNumber(n - 1000)}` : ''}`
  const rest = n % 1000
  return `${spellNumber(Math.floor(n / 1000))} ribu${rest ? ` ${spellNumber(rest)}` : ''}`
}

export const capitalizeWords = (text: string) =>
  text.replace(/\b[a-z]/g, (c) => c.toUpperCase())

export const reportClock = (iso: string) =>
  new Intl.DateTimeFormat('id-ID', {
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  })
    .format(new Date(iso))
    .replace('.', ':')

const offlineWords = { WRITTEN: 'tertulis', PRACTICAL: 'praktik' } as const
const kindLabels = { WRITTEN: 'Written', PRACTICAL: 'Practical' } as const

const subjectsOf = (
  rows: RoomReport['schedules'],
  label: (row: RoomReport['schedules'][number], name: string) => string,
) =>
  [
    ...new Set(
      rows.flatMap((row) => {
        const name = row.subjectName ?? row.packageTitle
        return name == null ? [] : [label(row, name)]
      }),
    ),
  ].join(', ')

export const onlineSubjectsOf = (schedules: RoomReport['schedules']) =>
  subjectsOf(
    schedules.filter((row) => row.deliveryMode !== 'OFFLINE'),
    (_, name) => name,
  )

export const offlineSubjectsOf = (schedules: RoomReport['schedules']) =>
  subjectsOf(
    schedules.filter((row) => row.deliveryMode === 'OFFLINE'),
    (row, name) =>
      row.offlineKind == null
        ? name
        : `${name} (${offlineWords[row.offlineKind]})`,
  )

export const buildReportLines = (schedules: RoomReport['schedules']) =>
  schedules.map((row, index) => ({
    key: row.scheduleId ?? row.activityId ?? String(index),
    title: row.packageTitle ?? row.subjectName ?? '-',
    offline: row.deliveryMode === 'OFFLINE',
    kind: row.offlineKind == null ? null : kindLabels[row.offlineKind],
    startsAt: formatPrintTime(row.startsAt),
    endsAt: formatPrintTime(row.endsAt),
    registered: row.registeredCount,
    present: row.registeredCount - row.absentCount,
    absent: row.absentCount,
    started: row.startedCount ?? '-',
    submitted: row.submittedCount ?? '-',
  }))
