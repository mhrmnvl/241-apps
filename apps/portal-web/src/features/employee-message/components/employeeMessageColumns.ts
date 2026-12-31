import { h } from 'vue'
import type { TableColumn } from '@mts241alikhlash/ui'
import type { EmployeeMessageAdmin } from '../types'

export function employeeLabel({ employeeName }: EmployeeMessageAdmin): string {
  return employeeName ?? 'Tidak ada di daftar pegawai'
}

export const employeeMessageColumns: TableColumn<EmployeeMessageAdmin>[] = [
  {
    accessorKey: 'employeeName',
    header: 'Pegawai',
    enableSorting: false,
    meta: { strong: true, mobile: 'title' },
    cell: ({ row }) => employeeLabel(row.original),
  },
  {
    accessorKey: 'employeePosition',
    header: 'Jabatan',
    enableSorting: false,
    meta: { mobileLabel: 'Jabatan' },
    cell: ({ row }) => row.original.employeePosition ?? '-',
  },
  {
    accessorKey: 'message',
    header: 'Pesan',
    meta: { mobileLabel: 'Pesan' },
    cell: ({ row }) =>
      h(
        'span',
        { class: 'line-clamp-2 max-w-md whitespace-normal' },
        row.original.message,
      ),
  },
]
