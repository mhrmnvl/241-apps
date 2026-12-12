import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { Input } from '@mts241alikhlash/ui/input'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { h } from 'vue'
import StatusBadge from '../../shared/components/StatusBadge.vue'
import { ADMISSION_TYPE_LABELS } from '../../shared/constants'
import type { AdmissionGradeDto } from '../../shared/types'
import type { EnrollmentRowDto } from '../types'

interface BuildEnrollmentColumnsOptions {
  canProcess: boolean
  selectable: boolean
  selected: string[]
  allSelected: boolean
  nisnInput: Record<string, string>
  grades: AdmissionGradeDto[]
  onToggle: (applicationId: string, checked: boolean) => void
  onToggleAll: (checked: boolean) => void
  onNisnChange: (applicationId: string, value: string) => void
  onView: (applicationId: string) => void
  onOpenPlacement: (row: EnrollmentRowDto) => void
}

export function buildEnrollmentColumns(
  options: BuildEnrollmentColumnsOptions,
): DataTableColumnDef<EnrollmentRowDto>[] {
  const gradeLabel = (row: EnrollmentRowDto): string => {
    if (!row.targetGradeLevel) return '-'
    const found = options.grades.find((g) => g.level === row.targetGradeLevel)
    return gradeText(found?.name ?? String(row.targetGradeLevel))
  }

  const selectCol: DataTableColumnDef<EnrollmentRowDto>[] =
    options.canProcess && options.selectable
      ? [
          {
            id: 'select',
            header: () =>
              h(
                'div',
                { class: 'flex items-center justify-center' },
                h(Checkbox, {
                  modelValue: options.allSelected,
                  'aria-label': 'Pilih semua',
                  'onUpdate:modelValue': (checked: boolean | 'indeterminate') =>
                    options.onToggleAll(checked === true),
                }),
              ),
            cell: ({ row }) =>
              h(
                'div',
                { class: 'flex items-center justify-center' },
                h(Checkbox, {
                  modelValue: options.selected.includes(
                    row.original.applicationId,
                  ),
                  'aria-label': `Pilih ${row.original.applicantName}`,
                  'onUpdate:modelValue': (checked: boolean | 'indeterminate') =>
                    options.onToggle(
                      row.original.applicationId,
                      checked === true,
                    ),
                }),
              ),
            meta: { align: 'center' },
            enableSorting: false,
          },
        ]
      : []

  return [
    ...selectCol,
    {
      accessorKey: 'registrationNumber',
      header: 'No. Pendaftaran',
      meta: { align: 'center' },
    },
    {
      accessorKey: 'applicantName',
      header: 'Nama Pendaftar',
      meta: { align: 'left', strong: true },
      cell: ({ row }) =>
        h(
          'button',
          {
            type: 'button',
            class:
              'cursor-pointer text-left font-medium text-foreground transition-colors hover:text-primary hover:underline',
            onClick: () => options.onView(row.original.applicationId),
          },
          row.original.applicantName,
        ),
    },
    {
      id: 'nis',
      header: 'NIS',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.nis ?? '-',
    },
    {
      id: 'nisn',
      header: 'NISN',
      meta: { align: 'center' },
      cell: ({ row }) =>
        options.canProcess && options.selectable && !row.original.nisn
          ? h(Input, {
              modelValue: options.nisnInput[row.original.applicationId] ?? '',
              'onUpdate:modelValue': (value: string | number) => {
                options.onNisnChange(row.original.applicationId, String(value))
              },
              'data-test': 'nisn-input',
              inputmode: 'numeric',
              maxlength: 20,
              placeholder: 'Isi NISN',
              'aria-label': `NISN ${row.original.applicantName}`,
              class: 'w-36',
            })
          : (row.original.nisn ?? '-'),
    },
    {
      accessorKey: 'waveName',
      header: 'Gelombang',
      meta: { align: 'center' },
    },
    {
      id: 'admissionType',
      header: 'Jenis',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const text = row.original.admissionType
          ? ADMISSION_TYPE_LABELS[row.original.admissionType]
          : '-'
        if (options.canProcess && row.original.status === 'ACCEPTED') {
          return h(
            'button',
            {
              type: 'button',
              class: 'cursor-pointer hover:text-primary hover:underline',
              onClick: () => options.onOpenPlacement(row.original),
            },
            text,
          )
        }
        return h('span', text)
      },
    },
    {
      id: 'targetGradeLevel',
      header: 'Tingkat',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const text = gradeLabel(row.original)
        if (options.canProcess && row.original.status === 'ACCEPTED') {
          return h(
            'button',
            {
              type: 'button',
              class: 'cursor-pointer hover:text-primary hover:underline',
              onClick: () => options.onOpenPlacement(row.original),
            },
            text,
          )
        }
        return h('span', text)
      },
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) => h(StatusBadge, { status: row.original.status }),
    },
    {
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      enableSorting: false,
      cell: ({ row }) => {
        const canEditPlacement =
          options.canProcess && row.original.status === 'ACCEPTED'
        return h(ActionCell, {
          viewLabel: 'Lihat detail',
          editLabel: canEditPlacement ? 'Atur jenis dan kelas' : undefined,
          hideEdit: !canEditPlacement,
          hideDelete: true,
          onView: () => options.onView(row.original.applicationId),
          onEdit: () => options.onOpenPlacement(row.original),
        })
      },
    },
  ]
}
