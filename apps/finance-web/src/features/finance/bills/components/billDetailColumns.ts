import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { createPersonColumn } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { BILL_ADJUSTMENT_KIND_LABELS } from '../../shared/config'
import type {
  BillAdjustmentItem,
  BillLineItem,
  TableColumn,
} from '../../shared/types'

export function createBillItemColumns(options: {
  canAdjust: boolean
  isBillVoided: boolean
  onAdjust: (itemId: string) => void
}): TableColumn<BillLineItem>[] {
  return [
    {
      accessorKey: 'description',
      header: 'Komponen Biaya',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) => row.original.description,
    },
    {
      accessorKey: 'amount',
      header: 'Nominal',
      meta: {
        align: 'right',
        mobileLabel: 'Nominal',
        mobileValue: (row: BillLineItem) => formatRupiah(row.amount),
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, formatRupiah(row.original.amount)),
    },
    {
      accessorKey: 'waivedAmount',
      header: 'Potongan',
      meta: {
        align: 'right',
        mobileLabel: 'Potongan',
        mobileValue: (row: BillLineItem) => formatRupiah(row.waivedAmount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          formatRupiah(row.original.waivedAmount),
        ),
    },
    {
      accessorKey: 'writtenOffAmount',
      header: 'Hapus Buku',
      meta: {
        align: 'right',
        mobileLabel: 'Hapus Buku',
        mobileValue: (row: BillLineItem) => formatRupiah(row.writtenOffAmount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          formatRupiah(row.original.writtenOffAmount),
        ),
    },
    {
      accessorKey: 'paidAmount',
      header: 'Dibayar',
      meta: {
        align: 'right',
        mobileLabel: 'Dibayar',
        mobileValue: (row: BillLineItem) => formatRupiah(row.paidAmount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          formatRupiah(row.original.paidAmount),
        ),
    },
    {
      accessorKey: 'remainingAmount',
      header: 'Sisa',
      meta: {
        align: 'right',
        mobileLabel: 'Sisa',
        mobileValue: (row: BillLineItem) => formatRupiah(row.remainingAmount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums' },
          formatRupiah(row.original.remainingAmount),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const item = row.original
        const adjustable =
          options.canAdjust &&
          !options.isBillVoided &&
          !item.isVoided &&
          item.remainingAmount > 0
        if (!adjustable) return '-'
        return h(
          Button,
          {
            type: 'button',
            variant: 'outline',
            size: 'xs',
            onClick: () => options.onAdjust(item.id),
          },
          () => 'Koreksi',
        )
      },
    },
  ]
}

export function createBillAdjustmentColumns(
  itemsById: ReadonlyMap<string, BillLineItem>,
): TableColumn<BillAdjustmentItem>[] {
  return [
    {
      accessorKey: 'createdAt',
      header: 'Tanggal',
      meta: {
        mobileLabel: 'Tanggal',
        mobileValue: (row: BillAdjustmentItem) => formatDate(row.createdAt),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatDate(row.original.createdAt),
        ),
    },
    {
      accessorKey: 'kind',
      header: 'Jenis Koreksi',
      meta: {
        strong: true,
        mobile: 'title',
        mobileValue: (row: BillAdjustmentItem) =>
          BILL_ADJUSTMENT_KIND_LABELS[row.kind],
      },
      cell: ({ row }) => BILL_ADJUSTMENT_KIND_LABELS[row.original.kind],
    },
    {
      id: 'billItemId',
      accessorFn: (row) =>
        itemsById.get(row.billItemId)?.description ?? row.billItemId,
      header: 'Komponen',
      meta: {
        mobileLabel: 'Komponen',
        mobileValue: (row: BillAdjustmentItem) =>
          itemsById.get(row.billItemId)?.description ?? row.billItemId,
      },
      cell: ({ row }) =>
        itemsById.get(row.original.billItemId)?.description ??
        row.original.billItemId,
    },
    {
      accessorKey: 'amount',
      header: 'Nominal',
      meta: {
        align: 'right',
        mobileLabel: 'Nominal',
        mobileValue: (row: BillAdjustmentItem) => formatRupiah(row.amount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.amount),
        ),
    },
    {
      accessorKey: 'reason',
      header: 'Alasan',
      meta: { mobileLabel: 'Alasan' },
      cell: ({ row }) => row.original.reason,
    },
    createPersonColumn<BillAdjustmentItem>(
      'approvedByName',
      'Disetujui Oleh',
      (row) => row.approvedByName,
    ),
  ]
}
