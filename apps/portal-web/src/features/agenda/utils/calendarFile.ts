import type { AgendaSummary } from '../types'

const LINE_BYTES = 74

type CalendarEntry = Pick<
  AgendaSummary,
  'slug' | 'title' | 'location' | 'startTime' | 'endTime'
>

function utcStamp(time: string): string {
  return `${new Date(time).toISOString().slice(0, 19).replace(/[-:]/g, '')}Z`
}

function escapeText(text: string): string {
  return text.replace(/[\\;,]/g, '\\$&').replace(/\r?\n/g, '\\n')
}

function foldLine(line: string): string {
  const encoder = new TextEncoder()
  let folded = ''
  let bytes = 0
  for (const letter of line) {
    const size = encoder.encode(letter).length
    if (bytes + size > LINE_BYTES) {
      folded += '\r\n '
      bytes = 1
    }
    folded += letter
    bytes += size
  }
  return folded
}

export function calendarFile(entries: CalendarEntry[], origin: string): string {
  return [
    'BEGIN:VCALENDAR',
    'VERSION:2.0',
    'PRODID:-//MTs Persis 241 Al-Ikhlash//Agenda//ID',
    ...entries.flatMap((entry) => [
      'BEGIN:VEVENT',
      `UID:${entry.slug}@${new URL(origin).hostname}`,
      `DTSTAMP:${utcStamp(entry.startTime)}`,
      `DTSTART:${utcStamp(entry.startTime)}`,
      `DTEND:${utcStamp(entry.endTime ?? entry.startTime)}`,
      `SUMMARY:${escapeText(entry.title)}`,
      `LOCATION:${escapeText(entry.location ?? '')}`,
      `URL:${origin}/agenda/${entry.slug}`,
      'END:VEVENT',
    ]),
    'END:VCALENDAR',
    '',
  ]
    .map(foldLine)
    .join('\r\n')
}

export function calendarHref(entries: CalendarEntry[]): string {
  return `data:text/calendar;charset=utf-8,${encodeURIComponent(calendarFile(entries, window.location.origin))}`
}
