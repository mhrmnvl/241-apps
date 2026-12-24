import { genderInitial } from '@mts241alikhlash/web-shared/constants/labels'
import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import {
  toExtracurricularGrade,
  type ExtracurricularGrade,
  type ExtracurricularScore,
} from '../types'
import { createExtracurricularDescriptionColumn } from './extracurricularDescriptionColumn'

const NONE = 'none'

export function createExtracurricularColumns(options: {
  canManage: () => boolean
  predicateOptions: () => { value: ExtracurricularGrade; label: string }[]
  onUpdate: (enrollmentId: string, patch: Partial<ExtracurricularScore>) => void
  onEditDescription?: (row: ExtracurricularScore) => void
}): DataTableColumnDef<ExtracurricularScore>[] {
  return [
    {
      id: 'no',
      header: 'No',
      size: 56,
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => row.index + 1,
    },
    {
      id: 'name',
      header: 'Nama Siswa',
      accessorFn: (row) => row.studentName ?? '',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => row.original.studentName ?? '-',
    },
    {
      id: 'nis',
      header: 'NIS',
      accessorFn: (row) => row.studentNis ?? '',
      meta: {
        align: 'center',
        mobileLabel: 'NIS',
        mobileValue: (row: ExtracurricularScore) => row.studentNis ?? '-',
      },
      cell: ({ row }) => row.original.studentNis ?? '-',
    },
    {
      id: 'nisn',
      header: 'NISN',
      accessorFn: (row) => row.studentNisn ?? '',
      meta: {
        align: 'center',
        mobileLabel: 'NISN',
        mobileValue: (row: ExtracurricularScore) => row.studentNisn ?? '-',
      },
      cell: ({ row }) => row.original.studentNisn ?? '-',
    },
    {
      id: 'gender',
      header: 'L/P',
      size: 56,
      accessorFn: (row) => genderInitial(row.studentGender),
      meta: {
        align: 'center',
        mobileLabel: 'L/P',
        mobileValue: (row: ExtracurricularScore) =>
          genderInitial(row.studentGender),
      },
      cell: ({ row }) => genderInitial(row.original.studentGender),
    },
    {
      id: 'tingkat',
      header: 'Tingkat',
      accessorFn: (row) => gradeText(row.gradeName),
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Tingkat',
        mobileValue: (row: ExtracurricularScore) => gradeText(row.gradeName),
      },
      cell: ({ row }) => gradeText(row.original.gradeName),
    },
    {
      id: 'classroom',
      header: 'Kelas',
      accessorFn: (row) => row.classroomCode ?? '',
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Kelas',
        mobileValue: (row: ExtracurricularScore) => row.classroomCode ?? '-',
      },
      cell: ({ row }) => row.original.classroomCode ?? '-',
    },
    {
      id: 'grade',
      header: 'Nilai',
      size: 170,
      enableSorting: false,
      meta: { align: 'center', mobileLabel: 'Nilai' },
      cell: ({ row }) =>
        h(
          Select,
          {
            modelValue: row.original.grade ?? undefined,
            disabled: !options.canManage(),
            'onUpdate:modelValue': (v: AcceptableValue) =>
              options.onUpdate(row.original.enrollmentId, {
                grade:
                  v === NONE || typeof v !== 'string'
                    ? null
                    : toExtracurricularGrade(v),
              }),
          },
          () => [
            h(
              SelectTrigger,
              {
                class: 'mx-auto w-40',
                'aria-label': `Nilai ${row.original.studentName ?? ''}`,
              },
              () => h(SelectValue, { placeholder: 'Pilih nilai' }),
            ),
            h(SelectContent, null, () => [
              h(SelectItem, { value: NONE }, () => 'Belum dinilai'),
              ...options
                .predicateOptions()
                .map((g) => h(SelectItem, { value: g.value }, () => g.label)),
            ]),
          ],
        ),
    },
    createExtracurricularDescriptionColumn(options),
  ]
}
