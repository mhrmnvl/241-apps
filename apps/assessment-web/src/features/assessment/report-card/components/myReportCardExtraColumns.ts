import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import type {
  ReportCardAchievementDto,
  ReportCardCocurricularDto,
  ReportCardExtracurricularDto,
  ReportCardPersonalityDto,
} from '../types'

function mutedDash(value: string | null | undefined) {
  const text = value?.trim()
  return text ? text : h('span', { class: 'text-muted-foreground' }, '-')
}

function wrappedDash(value: string | null | undefined) {
  const text = value?.trim()
  return text
    ? h(
        'span',
        { class: 'block min-w-56 whitespace-normal break-words normal-nums' },
        text,
      )
    : h('span', { class: 'text-muted-foreground' }, '-')
}

function noColumn<T extends object>(): DataTableColumnDef<T> {
  return {
    id: 'no',
    header: 'No',
    size: 48,
    enableSorting: false,
    meta: { align: 'center', mobile: 'hide', fixed: true },
    cell: ({ row }) => String(row.index + 1),
  }
}

export interface MyAbsenceRow {
  label: string
  count: number
  toneClass: string
}

export const myReportCardAbsenceColumns: DataTableColumnDef<MyAbsenceRow>[] = [
  noColumn(),
  {
    accessorKey: 'label',
    header: 'Keterangan',
    meta: { align: 'left', strong: true, mobile: 'title' },
  },
  {
    accessorKey: 'count',
    header: 'Jumlah',
    size: 140,
    meta: {
      align: 'center',
      mobileLabel: 'Jumlah',
      mobileValue: (row: MyAbsenceRow) => `${row.count} hari`,
    },
    cell: ({ row }) =>
      h(
        'span',
        { class: `font-medium tabular-nums ${row.original.toneClass}` },
        `${row.original.count} hari`,
      ),
  },
]

export const myReportCardPersonalityColumns: DataTableColumnDef<ReportCardPersonalityDto>[] =
  [
    noColumn(),
    {
      accessorKey: 'aspect',
      header: 'Aspek',
      meta: { align: 'left', strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'letter',
      header: 'Predikat',
      size: 96,
      meta: {
        align: 'center',
        mobileLabel: 'Predikat',
        mobileValue: (row: ReportCardPersonalityDto) =>
          row.word ?? row.letter ?? '-',
      },
      cell: ({ row }) => mutedDash(row.original.word ?? row.original.letter),
    },
    {
      accessorKey: 'description',
      header: 'Keterangan',
      meta: {
        align: 'left',
        mobileLabel: 'Keterangan',
        mobileValue: (row: ReportCardPersonalityDto) => row.description || '-',
      },
      cell: ({ row }) => wrappedDash(row.original.description),
    },
  ]

export const myReportCardExtracurricularColumns: DataTableColumnDef<ReportCardExtracurricularDto>[] =
  [
    noColumn(),
    {
      accessorKey: 'name',
      header: 'Ekstrakurikuler',
      meta: { align: 'left', strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'predicate',
      header: 'Predikat',
      size: 120,
      meta: {
        align: 'center',
        mobileLabel: 'Predikat',
        mobileValue: (row: ReportCardExtracurricularDto) =>
          row.word ?? row.predicate ?? '-',
      },
      cell: ({ row }) => mutedDash(row.original.word ?? row.original.predicate),
    },
    {
      accessorKey: 'description',
      header: 'Keterangan',
      meta: {
        align: 'left',
        mobileLabel: 'Keterangan',
        mobileValue: (row: ReportCardExtracurricularDto) =>
          row.description ?? '-',
      },
      cell: ({ row }) => wrappedDash(row.original.description),
    },
  ]

export const myReportCardCocurricularColumns: DataTableColumnDef<ReportCardCocurricularDto>[] =
  [
    noColumn(),
    {
      accessorKey: 'dimension',
      header: 'Dimensi',
      meta: { align: 'left', strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'predicate',
      header: 'Predikat',
      size: 140,
      meta: {
        align: 'center',
        mobileLabel: 'Predikat',
        mobileValue: (row: ReportCardCocurricularDto) => row.predicate || '-',
      },
      cell: ({ row }) => mutedDash(row.original.predicate),
    },
    {
      accessorKey: 'description',
      header: 'Deskripsi',
      meta: {
        align: 'left',
        mobileLabel: 'Deskripsi',
        mobileValue: (row: ReportCardCocurricularDto) => row.description || '-',
      },
      cell: ({ row }) => wrappedDash(row.original.description),
    },
  ]

export const myReportCardAchievementColumns: DataTableColumnDef<ReportCardAchievementDto>[] =
  [
    noColumn(),
    {
      accessorKey: 'name',
      header: 'Prestasi',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => wrappedDash(row.original.name),
    },
    {
      accessorKey: 'field',
      header: 'Bidang',
      meta: {
        align: 'left',
        mobileLabel: 'Bidang',
        mobileValue: (row: ReportCardAchievementDto) => row.field ?? '-',
      },
      cell: ({ row }) => mutedDash(row.original.field),
    },
    {
      accessorKey: 'level',
      header: 'Tingkat',
      size: 120,
      meta: {
        align: 'center',
        mobileLabel: 'Tingkat',
        mobileValue: (row: ReportCardAchievementDto) => row.level ?? '-',
      },
      cell: ({ row }) => mutedDash(row.original.level),
    },
    {
      accessorKey: 'rank',
      header: 'Peringkat',
      size: 120,
      meta: {
        align: 'center',
        mobileLabel: 'Peringkat',
        mobileValue: (row: ReportCardAchievementDto) => row.rank ?? '-',
      },
      cell: ({ row }) => mutedDash(row.original.rank),
    },
  ]
