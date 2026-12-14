import { h } from 'vue'
import { ListChecks } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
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
  type CocurricularActivity,
  type CocurricularLevel,
  type CocurricularStudent,
} from '../types'

const NONE = 'none'

function genderLetter(row: CocurricularStudent): string {
  if (row.studentGender === 'MALE') return 'L'
  if (row.studentGender === 'FEMALE') return 'P'
  return '-'
}

export function createCocurricularActivityColumns(options: {
  canManage: () => boolean
  totalStudents: () => number
  scoredCount: (activity: CocurricularActivity) => number
  onOpenScoring: (activity: CocurricularActivity) => void
  onEdit: (activity: CocurricularActivity) => void
  onDelete: (activity: CocurricularActivity) => Promise<void>
}): DataTableColumnDef<CocurricularActivity>[] {
  return [
    {
      id: 'no',
      header: 'No',
      size: 56,
      meta: { align: 'center' },
      cell: ({ row }) => row.index + 1,
    },
    {
      id: 'dimension',
      accessorFn: (row) => row.dimension,
      header: 'DPL/Panca Cinta',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => row.original.dimension,
    },
    {
      id: 'description',
      accessorFn: (row) => row.description,
      header: 'Deskripsi',
      meta: {
        align: 'left',
        mobileLabel: 'Deskripsi',
        mobileValue: (row: CocurricularActivity) => row.description,
      },
      cell: ({ row }) => row.original.description,
    },
    {
      id: 'scored',
      accessorFn: (row) => options.scoredCount(row),
      header: 'Nilai',
      meta: {
        align: 'center',
        mobileLabel: 'Nilai',
        mobileValue: (row: CocurricularActivity) =>
          `${options.scoredCount(row)}/${options.totalStudents()}`,
      },
      cell: ({ row }) =>
        `${options.scoredCount(row.original)}/${options.totalStudents()}`,
    },
    {
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          editLabel: 'Ubah',
          hideEdit: !row.original.canEdit,
          hideDelete: !row.original.canEdit,
          deleteTitle: `Hapus ${row.original.dimension}?`,
          deleteDescription:
            'Kegiatan dan nilai semua siswanya akan dihapus dari rapor.',
          items: [
            {
              label: options.canManage() ? 'Penilaian' : 'Lihat Nilai',
              icon: ListChecks,
              onClick: () => options.onOpenScoring(row.original),
            },
          ],
          onEdit: () => options.onEdit(row.original),
          onDelete: async ({
            closeAlert,
            setLoading,
          }: {
            closeAlert: () => void
            setLoading: (state: boolean) => void
          }) => {
            setLoading(true)
            try {
              await options.onDelete(row.original)
              closeAlert()
            } finally {
              setLoading(false)
            }
          },
        }),
    },
  ]
}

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
      accessorFn: genderLetter,
      header: 'L/P',
      size: 56,
      meta: {
        align: 'center',
        mobileLabel: 'L/P',
        mobileValue: genderLetter,
      },
      cell: ({ row }) => genderLetter(row.original),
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
