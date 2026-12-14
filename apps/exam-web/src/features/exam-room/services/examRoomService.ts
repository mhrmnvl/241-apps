import type { MonitorAbilities } from '../types'
import {
  examRoomMonitorService,
  type MonitorPage,
  type Outcome,
  type RosterPage,
} from './examRoomMonitorService'
import { examRoomReportService } from './examRoomReportService'

export type { MonitorPage, Outcome, RosterPage }

export const examRoomService = {
  ...examRoomMonitorService,
  ...examRoomReportService,
}

export const abilitiesFor = (
  hasPermission: (permission: string) => boolean,
): MonitorAbilities => ({
  supervise:
    hasPermission('exam-rooms.supervise') ||
    hasPermission('exam-rooms.manage-all'),
  recover:
    hasPermission('exam-rooms.technician') ||
    hasPermission('exam-rooms.manage-all'),
})
