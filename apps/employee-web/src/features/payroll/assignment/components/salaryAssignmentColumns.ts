import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Trash2 } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { DRIVER_LABEL } from '../../shared/labels'
import type { SalaryAssignment } from '../types'

function formatAssignmentAmount(assignment: SalaryAssignment): string {
  if (assignment.rate !== null && assignment.rate !== undefined) {
    return `${formatRupiah(assignment.rate)} / satuan`
  }
  return formatRupiah(assignment.amount)
}

export function createCurrentSalaryAssignmentColumns(
  canUpdate: boolean,
  onRemove: (assignment: SalaryAssignment) => void,
): DataTableColumnDef<SalaryAssignment>[] {
  const columns: DataTableColumnDef<SalaryAssignment>[] = [
    {
      id: 'component',
      header: 'Komponen',
      meta: { align: 'left' },
      cell: ({ row }) => {
        const item = row.original
        return h('div', {}, [
          h('span', { class: 'block font-medium' }, item.component.name),
          item.component.driver
            ? h(
                'span',
                { class: 'block text-xs text-muted-foreground' },
                `× ${DRIVER_LABEL[item.component.driver].toLowerCase()}`,
              )
            : null,
        ])
      },
    },
    {
      id: 'type',
      header: 'Jenis',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const isDeduction = row.original.component.type === 'DEDUCTION'
        return h(
          Badge,
          { variant: isDeduction ? 'destructive' : 'secondary' },
          () => (isDeduction ? 'Potongan' : 'Menambah'),
        )
      },
    },
    {
      id: 'amount',
      header: 'Nilai',
      meta: { align: 'right' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium' },
          formatAssignmentAmount(row.original),
        ),
    },
    {
      id: 'effectiveFrom',
      header: 'Berlaku Mulai',
      meta: { align: 'center' },
      cell: ({ row }) => formatDate(row.original.effectiveFrom),
    },
  ]

  if (canUpdate) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const item = row.original
        return h(
          Button,
          {
            size: 'sm',
            variant: 'outline',
            class: 'text-destructive',
            onClick: () => onRemove(item),
          },
          () => [h(Trash2, { class: 'mr-1.5 size-4' }), 'Hapus Penetapan'],
        )
      },
    })
  }

  return columns
}

export function createSupersededSalaryAssignmentColumns(): DataTableColumnDef<SalaryAssignment>[] {
  return [
    {
      id: 'component',
      header: 'Komponen',
      meta: { align: 'left' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'text-muted-foreground' },
          row.original.component.name,
        ),
    },
    {
      id: 'amount',
      header: 'Nilai',
      meta: { align: 'right' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium text-muted-foreground' },
          formatAssignmentAmount(row.original),
        ),
    },
    {
      id: 'effectivePeriod',
      header: 'Periode Berlaku',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const item = row.original
        return h(
          'span',
          { class: 'text-muted-foreground' },
          `${item.effectiveFrom.slice(0, 10)} – ${item.effectiveTo?.slice(0, 10) ?? ''}`,
        )
      },
    },
  ]
}
