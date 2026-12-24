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
  can: (permission: string) => boolean,
): MonitorAbilities => ({
  supervise: can('exam-rooms.supervise') || can('exam-rooms.manage-all'),
  recover: can('exam-rooms.technician') || can('exam-rooms.manage-all'),
})
