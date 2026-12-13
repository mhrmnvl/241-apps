import { h, type Component } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import {
  History,
  Laptop,
  NotebookPen,
  RefreshCw,
  Timer,
  Undo2,
  UserX,
} from '@lucide/vue'
import type { MonitorAbilities, RoomMonitorParticipant } from '../types'

export interface RoomParticipantColumnOptions extends MonitorAbilities {
  onTimeline: (row: RoomMonitorParticipant) => void
  onAbsence: (row: RoomMonitorParticipant) => void
  onFieldNote: (row: RoomMonitorParticipant) => void
  onRelease: (row: RoomMonitorParticipant) => void
  onReopen: (row: RoomMonitorParticipant) => void
  onReset: (row: RoomMonitorParticipant) => void
  onExtendTime: (row: RoomMonitorParticipant) => void
  onAllowLate: (row: RoomMonitorParticipant) => void
}

interface ParticipantActionItem {
  label: string
  icon: Component
  destructive?: boolean
  disabled?: boolean
  onClick: () => void
}

export function renderParticipantActionsCell(
  target: RoomMonitorParticipant,
  options: RoomParticipantColumnOptions,
) {
  if (!options.supervise && !options.recover) return null
  const items: ParticipantActionItem[] = []
  if (options.supervise) {
    items.push({
      label: 'Riwayat Kejadian',
      icon: History,
      onClick: () => options.onTimeline(target),
    })
  }
  items.push(
    {
      label: target.scheduleId
        ? 'Catat Absen'
        : 'Tidak ada jadwal ujian pada jam ini',
      icon: UserX,
      disabled: target.session != null || !target.scheduleId,
      onClick: () => options.onAbsence(target),
    },
    {
      label: 'Catat Pelanggaran',
      icon: NotebookPen,
      onClick: () => options.onFieldNote(target),
    },
    {
      label: 'Lepas Perangkat',
      icon: Laptop,
      onClick: () => options.onRelease(target),
    },
  )
  if (options.recover) {
    items.push(
      {
        label: 'Buka Kembali Sesi',
        icon: Undo2,
        onClick: () => options.onReopen(target),
      },
      {
        label: 'Tambah Waktu',
        icon: Timer,
        onClick: () => options.onExtendTime(target),
      },
      {
        label: 'Izinkan Masuk Terlambat',
        icon: Timer,
        onClick: () => options.onAllowLate(target),
      },
      {
        label: 'Reset Ulang Sesi',
        icon: RefreshCw,
        destructive: true,
        onClick: () => options.onReset(target),
      },
    )
  }
  return h(ActionCell, { hideEdit: true, hideDelete: true, items })
}
