import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { RouterLink } from 'vue-router'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { AttentionStudent } from '../types'

export function createAttentionStudentColumns(
  onOpenStudent: (student: AttentionStudent) => void,
): TableColumn<AttentionStudent>[] {
  return [
    {
      accessorKey: 'studentName',
      header: 'Nama Santri',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5' }, [
          h(
            RouterLink,
            {
              to: `/students/${row.original.studentId}`,
              class: 'font-medium text-primary hover:underline',
            },
            () => row.original.studentName,
          ),
          row.original.studentNis
            ? h(
                'span',
                { class: 'text-xs text-muted-foreground tabular-nums' },
                `NIS ${row.original.studentNis}`,
              )
            : null,
        ]),
    },
    {
      accessorKey: 'classroomName',
      header: 'Kelas',
      meta: {
        mobileLabel: 'Kelas',
        mobileValue: (row) => row.classroomName ?? '-',
      },
      cell: ({ row }) => row.original.classroomName ?? '-',
    },
    {
      accessorKey: 'violationCount',
      header: 'Pelanggaran',
      meta: { align: 'right', mobileLabel: 'Pelanggaran' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          String(row.original.violationCount),
        ),
    },
    {
      accessorKey: 'tardinessCount',
      header: 'Kesiangan',
      meta: { align: 'right', mobileLabel: 'Kesiangan' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          String(row.original.tardinessCount),
        ),
    },
    {
      accessorKey: 'totalPoints',
      header: 'Total Poin',
      meta: { align: 'right', mobileLabel: 'Total Poin' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums' },
          String(row.original.totalPoints),
        ),
    },
    {
      accessorKey: 'activeWarningLevel',
      header: 'SP Aktif',
      meta: {
        align: 'center',
        mobileLabel: 'SP Aktif',
        mobileValue: (row) =>
          row.activeWarningLevel ? `SP ${row.activeWarningLevel}` : '-',
      },
      cell: ({ row }) =>
        row.original.activeWarningLevel
          ? h(
              Badge,
              { variant: 'destructive' },
              () => `SP ${row.original.activeWarningLevel}`,
            )
          : h('span', { class: 'text-muted-foreground' }, '-'),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Button,
          {
            type: 'button',
            variant: 'outline',
            size: 'sm',
            onClick: () => onOpenStudent(row.original),
          },
          () => 'Profil',
        ),
    },
  ]
}
