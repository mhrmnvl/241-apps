import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Power } from '@lucide/vue'
import { ActionCell, createPersonColumn } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type {
  FeeTypeItem,
  StudentFeeConcessionItem,
  TableColumn,
} from '../../shared/types'
import type { PayerLookupDisplay } from '../composables/useFeeConfigs'

export function createConcessionColumns(options: {
  payersByUserId: ReadonlyMap<string, PayerLookupDisplay>
  feeTypesById: ReadonlyMap<string, FeeTypeItem>
  canManage: boolean
  onEdit: (row: StudentFeeConcessionItem) => void
  onToggleStatus: (row: StudentFeeConcessionItem) => void
}): TableColumn<StudentFeeConcessionItem>[] {
  return [
    {
      id: 'payerName',
      accessorFn: (row) =>
        options.payersByUserId.get(row.userId)?.name ?? row.userId,
      header: 'Santri / Pendaftar',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) => {
        const payer = options.payersByUserId.get(row.original.userId)
        if (!payer) return row.original.userId
        return h('div', { class: 'flex flex-col' }, [
          h('span', payer.name),
          h(
            'span',
            { class: 'text-control text-muted-foreground tabular-nums' },
            payer.code,
          ),
        ])
      },
    },
    {
      id: 'feeTypeId',
      accessorFn: (row) =>
        options.feeTypesById.get(row.feeTypeId)?.name ?? row.feeTypeId,
      header: 'Jenis Biaya',
      meta: {
        mobileLabel: 'Jenis Biaya',
        mobileValue: (row: StudentFeeConcessionItem) =>
          options.feeTypesById.get(row.feeTypeId)?.name ?? row.feeTypeId,
      },
      cell: ({ row }) =>
        options.feeTypesById.get(row.original.feeTypeId)?.name ??
        row.original.feeTypeId,
    },
    {
      accessorKey: 'discountValue',
      header: 'Potongan',
      meta: {
        align: 'right',
        mobileLabel: 'Potongan',
        mobileValue: (row: StudentFeeConcessionItem) =>
          row.discountType === 'PERCENTAGE'
            ? `${row.discountValue}%`
            : formatRupiah(row.discountValue),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums whitespace-nowrap' },
          row.original.discountType === 'PERCENTAGE'
            ? `${row.original.discountValue}%`
            : formatRupiah(row.original.discountValue),
        ),
    },
    {
      accessorKey: 'effectiveFrom',
      header: 'Masa Berlaku',
      meta: {
        mobileLabel: 'Masa Berlaku',
        mobileValue: (row: StudentFeeConcessionItem) =>
          `${formatDate(row.effectiveFrom)} s.d. ${row.effectiveTo ? formatDate(row.effectiveTo) : 'Seterusnya'}`,
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          `${formatDate(row.original.effectiveFrom)} s.d. ${
            row.original.effectiveTo
              ? formatDate(row.original.effectiveTo)
              : 'Seterusnya'
          }`,
        ),
    },
    {
      accessorKey: 'reason',
      header: 'Alasan',
      meta: { truncate: true, mobileLabel: 'Alasan' },
      cell: ({ row }) => row.original.reason,
    },
    createPersonColumn<StudentFeeConcessionItem>(
      'approvedByName',
      'Disetujui Oleh',
      (row) => row.approvedByName,
    ),
    {
      accessorKey: 'isActive',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: StudentFeeConcessionItem) =>
          row.isActive ? 'Aktif' : 'Nonaktif',
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isActive ? 'success' : 'secondary' },
          () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          'data-concession-id': row.original.id,
          editLabel: 'Ubah',
          hideEdit: !options.canManage,
          hideDelete: true,
          items: options.canManage
            ? [
                {
                  label: row.original.isActive ? 'Nonaktifkan' : 'Aktifkan',
                  icon: Power,
                  onClick: () => options.onToggleStatus(row.original),
                },
              ]
            : [],
          onEdit: () => options.onEdit(row.original),
        }),
    },
  ]
}
