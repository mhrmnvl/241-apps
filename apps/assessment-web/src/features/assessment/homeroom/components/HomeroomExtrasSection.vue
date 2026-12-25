<script setup lang="ts">
import {
  DataTable,
  DataTableEmpty,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type {
  HomeroomAchievementDto,
  HomeroomCocurricularDto,
  HomeroomExtracurricularDto,
  PredicateLetter,
} from '../types'

defineProps<{
  cocurriculars: HomeroomCocurricularDto[]
  extracurriculars: HomeroomExtracurricularDto[]
  achievements: HomeroomAchievementDto[]
}>()

const PREDICATE_LABELS: Record<PredicateLetter, string> = {
  A: 'Sangat baik',
  B: 'Baik',
  C: 'Cukup',
  D: 'Perlu bimbingan',
}

const cocurricularColumns: DataTableColumnDef<HomeroomCocurricularDto>[] = [
  {
    id: 'dimension',
    header: 'DPL/Panca Cinta',
    meta: { align: 'left', strong: true },
    cell: ({ row }) => row.original.dimension,
  },
  {
    id: 'predicate',
    header: 'Nilai',
    meta: { align: 'center' },
    cell: ({ row }) =>
      row.original.predicate.charAt(0).toUpperCase() +
      row.original.predicate.slice(1),
  },
  {
    id: 'description',
    header: 'Deskripsi',
    meta: { align: 'left' },
    cell: ({ row }) => row.original.description,
  },
]

const extracurricularColumns: DataTableColumnDef<HomeroomExtracurricularDto>[] =
  [
    {
      id: 'name',
      header: 'Ekstrakurikuler',
      meta: { align: 'left', strong: true },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'grade',
      header: 'Nilai',
      meta: { align: 'center' },
      cell: ({ row }) =>
        row.original.grade ? PREDICATE_LABELS[row.original.grade] : '-',
    },
    {
      id: 'description',
      header: 'Deskripsi',
      meta: { align: 'left' },
      cell: ({ row }) => row.original.description ?? '-',
    },
  ]

const achievementColumns: DataTableColumnDef<HomeroomAchievementDto>[] = [
  {
    id: 'name',
    header: 'Jenis Prestasi',
    meta: { align: 'left', strong: true },
    cell: ({ row }) => row.original.name,
  },
  {
    id: 'level',
    header: 'Tingkat',
    meta: { align: 'center' },
    cell: ({ row }) => row.original.level ?? '-',
  },
  {
    id: 'rank',
    header: 'Juara',
    meta: { align: 'center' },
    cell: ({ row }) => row.original.rank ?? '-',
  },
  {
    id: 'field',
    header: 'Bidang',
    meta: { align: 'center' },
    cell: ({ row }) => row.original.field ?? '-',
  },
]
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Kokurikuler</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-2"
    >
      <DataTable
        mobile="cards"
        :columns="cocurricularColumns"
        :data="cocurriculars"
        item-label="kegiatan"
        hide-pagination
      >
        <template #empty>
          <DataTableEmpty message="Belum ada nilai kokurikuler." />
        </template>
      </DataTable>
    </CardContent>
  </Card>

  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Ekstrakurikuler</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-2"
    >
      <DataTable
        mobile="cards"
        :columns="extracurricularColumns"
        :data="extracurriculars"
        item-label="ekstrakurikuler"
        hide-pagination
      >
        <template #empty>
          <DataTableEmpty message="Belum ada nilai ekstrakurikuler." />
        </template>
      </DataTable>
    </CardContent>
  </Card>

  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Prestasi</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <DataTable
        mobile="cards"
        :columns="achievementColumns"
        :data="achievements"
        item-label="prestasi"
        hide-pagination
      >
        <template #empty>
          <DataTableEmpty
            message="Belum ada prestasi. Prestasi dicatat di aplikasi Akademik."
          />
        </template>
      </DataTable>
    </CardContent>
  </Card>
</template>
