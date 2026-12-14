import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Input } from '@mts241alikhlash/ui/input'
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
  EXTRACURRICULAR_GRADES,
  toExtracurricularGrade,
  type ExtracurricularScore,
} from '../types'

const NONE = 'none'

function genderLetter(row: ExtracurricularScore): string {
  if (row.studentGender === 'MALE') return 'L'
  if (row.studentGender === 'FEMALE') return 'P'
  return '-'
}

export function createExtracurricularColumns(options: {
  canManage: () => boolean
  onUpdate: (
    enrollmentId: string,
    patch: Partial<ExtracurricularScore>,
  ) => void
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
      accessorFn: genderLetter,
      meta: {
        align: 'center',
        mobileLabel: 'L/P',
        mobileValue: genderLetter,
      },
      cell: ({ row }) => genderLetter(row.original),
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
              ...EXTRACURRICULAR_GRADES.map((g) =>
                h(SelectItem, { value: g.value }, () => g.label),
              ),
            ]),
          ],
        ),
    },
    {
      id: 'description',
      header: 'Deskripsi',
      size: 480,
      minSize: 360,
      enableSorting: false,
      meta: { align: 'left', mobileLabel: 'Deskripsi' },
      cell: ({ row }) =>
        h(Input, {
          modelValue: row.original.description ?? '',
          maxlength: 500,
          class: 'min-w-80',
          disabled: !options.canManage(),
          'aria-label': `Deskripsi ${row.original.studentName ?? ''}`,
          'data-row-click-ignore': '',
          'onUpdate:modelValue': (v: string | number) =>
            options.onUpdate(row.original.enrollmentId, {
              description: String(v) || null,
            }),
        }),
    },
  ]
}
