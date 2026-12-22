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
import {
  COCURRICULAR_LEVELS,
  toCocurricularLevel,
  type CocurricularLevel,
  type CocurricularStudent,
} from '../types'

const NONE = 'none'

export function createCocurricularStudentColumns(options: {
  canManage: () => boolean
  activityId: () => string | null
  levelOf: (row: CocurricularStudent) => CocurricularLevel | null
  onSetLevel: (
    row: CocurricularStudent,
    level: CocurricularLevel | null,
  ) => void
}): DataTableColumnDef<CocurricularStudent>[] {
  return [
    {
      id: 'no',
      header: 'No',
      size: 56,
      meta: { align: 'center' },
      cell: ({ row }) => row.index + 1,
    },
    {
      id: 'name',
      accessorFn: (row) => row.studentName ?? '',
      header: 'Nama Siswa',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => row.original.studentName ?? '-',
    },
    {
      id: 'nis',
      accessorFn: (row) => row.studentNis ?? '',
      header: 'NIS',
      meta: {
        align: 'center',
        mobileLabel: 'NIS',
        mobileValue: (row: CocurricularStudent) => row.studentNis ?? '-',
      },
      cell: ({ row }) => row.original.studentNis ?? '-',
    },
    {
      id: 'nisn',
      accessorFn: (row) => row.studentNisn ?? '',
      header: 'NISN',
      meta: {
        align: 'center',
        mobileLabel: 'NISN',
        mobileValue: (row: CocurricularStudent) => row.studentNisn ?? '-',
      },
      cell: ({ row }) => row.original.studentNisn ?? '-',
    },
    {
      id: 'gender',
      accessorFn: (row) => genderInitial(row.studentGender),
      header: 'L/P',
      size: 56,
      meta: {
        align: 'center',
        mobileLabel: 'L/P',
        mobileValue: (row: CocurricularStudent) =>
          genderInitial(row.studentGender),
      },
      cell: ({ row }) => genderInitial(row.original.studentGender),
    },
    {
      id: 'level',
      accessorFn: (row) => {
        const id = options.activityId()
        return COCURRICULAR_LEVELS.findIndex(
          (l) => l.value === (id ? row.levels[id] : null),
        )
      },
      header: 'Nilai',
      size: 220,
      meta: { align: 'center', mobileLabel: 'Nilai' },
      cell: ({ row }) =>
        h(
          Select,
          {
            modelValue: options.levelOf(row.original) ?? undefined,
            disabled: !options.canManage(),
            'onUpdate:modelValue': (v: AcceptableValue) =>
              options.onSetLevel(
                row.original,
                v === NONE || typeof v !== 'string'
                  ? null
                  : toCocurricularLevel(v),
              ),
          },
          () => [
            h(
              SelectTrigger,
              {
                class: 'mx-auto w-44 justify-center gap-2',
                'aria-label': `Nilai ${row.original.studentName ?? ''}`,
              },
              () => h(SelectValue, { placeholder: 'Pilih nilai' }),
            ),
            h(SelectContent, null, () => [
              h(SelectItem, { value: NONE }, () => 'Belum dinilai'),
              ...COCURRICULAR_LEVELS.map((l) =>
                h(SelectItem, { value: l.value }, () => l.label),
              ),
            ]),
          ],
        ),
    },
  ]
}
