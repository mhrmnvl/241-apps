import { h } from 'vue'
import { CalendarCheck, PackagePlus, SquarePen } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import type { ActivityStatus, ExamActivityRecord } from '../types'

export interface ActivityColumnOptions {
  canManage: boolean
  onOpen: (item: ExamActivityRecord) => void
  onOpenStatus: (item: ExamActivityRecord, preset?: ActivityStatus) => void
  onAttach: (item: ExamActivityRecord) => void
}

export function renderActivityActionCell(
  row: ExamActivityRecord,
  options: ActivityColumnOptions,
) {
  return h(ActionCell, {
    manageLabel: 'Detail',
    hideEdit: true,
    hideDelete: true,
    items: [
      ...(row.status === 'DRAFT' && options.canManage
        ? [
            {
              label: 'Bagikan Jadwal',
              icon: CalendarCheck,
              onClick: () => options.onOpenStatus(row, 'SCHEDULED'),
            },
          ]
        : []),
      ...(row.packageId === null &&
      row.deliveryMode === 'ONLINE' &&
      options.canManage
        ? [
            {
              label: 'Pasang Paket',
              icon: PackagePlus,
              onClick: () => options.onAttach(row),
            },
          ]
        : []),
      ...(options.canManage
        ? [
            {
              label: 'Ubah Status',
              icon: SquarePen,
              onClick: () => options.onOpenStatus(row),
            },
          ]
        : []),
    ],
    onManage: () => options.onOpen(row),
  })
}
