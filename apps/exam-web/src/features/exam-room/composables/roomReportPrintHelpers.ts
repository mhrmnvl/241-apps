import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { examRoomService } from '../services/examRoomService'
import type { RoomReport, RoomReportSummary } from '../types'
import type { DayGroup } from './useReportHierarchy'

export interface PrintableReportDoc {
  key: string
  report: RoomReport
  room: {
    name: string
    currentSupervisorName: string | null
    technicianName: string | null
  }
}

export type ReportPrintScope = 'all' | 'day' | 'subject' | 'room'

export const formatReportDayLabel = (day: DayGroup): string =>
  formatDate(day.startsAt, 'long')

export async function waitForReportImages(): Promise<void> {
  const images = [
    ...document.querySelectorAll<HTMLImageElement>('.report-print-root img'),
  ]
  await Promise.all(
    images.map((image) =>
      image.complete
        ? Promise.resolve()
        : new Promise<void>((resolve) => {
            image.addEventListener('load', () => resolve(), { once: true })
            image.addEventListener('error', () => resolve(), { once: true })
          }),
    ),
  )
}

export async function fetchReportDoc(
  row: RoomReportSummary,
): Promise<PrintableReportDoc | null> {
  const [reportResult, rosterResult] = await Promise.all([
    examRoomService.loadReport(row.roomId, row.slotId),
    examRoomService.loadRoster(row.roomId, row.slotId),
  ])
  if (!reportResult.success) return null
  return {
    key: `${row.roomId}-${row.slotId}`,
    report: reportResult.data,
    room: {
      name: row.roomName,
      currentSupervisorName:
        rosterResult.meta?.room.currentSupervisorName ?? null,
      technicianName: rosterResult.meta?.room.technicianName ?? null,
    },
  }
}

export function selectPrintTargets(params: {
  scope: ReportPrintScope
  reports: RoomReportSummary[]
  days: DayGroup[]
  roomId: string
  dayId: string
  subjectId: string
}): RoomReportSummary[] {
  if (params.scope === 'room') {
    return params.reports
      .filter((row) => row.roomId === params.roomId)
      .sort((left, right) => left.startsAt.localeCompare(right.startsAt))
  }
  if (params.scope === 'day') {
    return (
      params.days.find((day) => day.id === params.dayId)?.subjects ?? []
    ).flatMap((subject) => subject.rooms)
  }
  if (params.scope === 'subject') {
    return params.days
      .flatMap((day) => day.subjects)
      .filter((subject) => subject.id === params.subjectId)
      .flatMap((subject) => subject.rooms)
  }
  return params.days.flatMap((day) =>
    day.subjects.flatMap((subject) => subject.rooms),
  )
}
