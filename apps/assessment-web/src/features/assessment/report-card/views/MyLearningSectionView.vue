<script setup lang="ts">
import { ATTENDANCE_STATUS_LABELS as LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { reportCardApi } from '../api/reportCardApi'
import {
  myReportCardAbsenceColumns,
  myReportCardAchievementColumns,
  myReportCardCocurricularColumns,
  myReportCardExtracurricularColumns,
  myReportCardPersonalityColumns,
  type MyAbsenceRow,
} from '../components/myReportCardExtraColumns'
import { reportCardKeys } from '../queryKeys'

type LearningSection =
  'absence' | 'conduct' | 'extracurricular' | 'cocurricular' | 'achievements'

const SECTION_META: Record<
  LearningSection,
  { title: string; itemLabel: string; emptyMessage: string }
> = {
  absence: {
    title: 'Kehadiran',
    itemLabel: 'kehadiran',
    emptyMessage: 'Belum ada data ketidakhadiran pada semester ini.',
  },
  conduct: {
    title: 'Sikap',
    itemLabel: 'sikap',
    emptyMessage: 'Belum ada penilaian sikap pada semester ini.',
  },
  extracurricular: {
    title: 'Ekstrakurikuler',
    itemLabel: 'ekstrakurikuler',
    emptyMessage: 'Belum ada data ekstrakurikuler pada semester ini.',
  },
  cocurricular: {
    title: 'Kokurikuler',
    itemLabel: 'kokurikuler',
    emptyMessage: 'Belum ada penilaian kokurikuler pada semester ini.',
  },
  achievements: {
    title: 'Prestasi',
    itemLabel: 'prestasi',
    emptyMessage: 'Belum ada data prestasi pada semester ini.',
  },
}

const route = useRoute()
const section = computed<LearningSection>(() => {
  const raw = route.meta.learningSection
  if (
    raw === 'absence' ||
    raw === 'conduct' ||
    raw === 'extracurricular' ||
    raw === 'cocurricular' ||
    raw === 'achievements'
  ) {
    return raw
  }
  return 'conduct'
})
const meta = computed(() => SECTION_META[section.value])

const summaryQuery = useQuery({
  queryKey: reportCardKeys.myLearningSummary(),
  queryFn: () => reportCardApi.getMyLearningSummary(),
})

const data = computed(() => summaryQuery.data.value ?? null)
const absenceRows = computed<MyAbsenceRow[]>(() => {
  const absence = data.value?.absence
  if (!absence) return []
  const { sickDays, excusedDays, absentDays } = absence
  return [
    { label: LABELS.SICK, count: sickDays, toneClass: 'text-warning' },
    { label: LABELS.EXCUSED, count: excusedDays, toneClass: 'text-info' },
    { label: LABELS.ABSENT, count: absentDays, toneClass: 'text-destructive' },
  ]
})
const noteLabel = computed(() =>
  section.value === 'conduct'
    ? 'Catatan Wali Kelas'
    : section.value === 'cocurricular'
      ? 'Catatan Kokurikuler'
      : null,
)
const noteText = computed(() => {
  if (section.value === 'conduct') return data.value?.homeroomNote?.trim() || ''
  if (section.value === 'cocurricular') {
    return data.value?.cocurricularNote?.trim() || ''
  }
  return ''
})
</script>

<template>
  <PageCard :title="meta.title">
    <ServiceUnavailable
      v-if="summaryQuery.isLoadingError.value"
      subject="Hasil belajar"
      message="Terjadi kesalahan saat mengambil data hasil belajar."
      :retry="() => void summaryQuery.refetch()"
      :is-retrying="summaryQuery.isFetching.value"
    />

    <template v-else>
      <DataTable
        v-if="section === 'absence'"
        mobile="cards"
        :columns="myReportCardAbsenceColumns"
        :data="absenceRows"
        :is-loading="summaryQuery.isPending.value"
        :item-label="meta.itemLabel"
        hide-pagination
      >
        <template #empty>
          <DataTableEmpty :message="meta.emptyMessage" />
        </template>
      </DataTable>

      <DataTable
        v-else-if="section === 'conduct'"
        mobile="cards"
        :columns="myReportCardPersonalityColumns"
        :data="data?.personality ?? []"
        :is-loading="summaryQuery.isPending.value"
        :item-label="meta.itemLabel"
        hide-pagination
      >
        <template #empty>
          <DataTableEmpty :message="meta.emptyMessage" />
        </template>
      </DataTable>

      <DataTable
        v-else-if="section === 'extracurricular'"
        mobile="cards"
        :columns="myReportCardExtracurricularColumns"
        :data="data?.extracurriculars ?? []"
        :is-loading="summaryQuery.isPending.value"
        :item-label="meta.itemLabel"
        hide-pagination
      >
        <template #empty>
          <DataTableEmpty :message="meta.emptyMessage" />
        </template>
      </DataTable>

      <DataTable
        v-else-if="section === 'cocurricular'"
        mobile="cards"
        :columns="myReportCardCocurricularColumns"
        :data="data?.cocurriculars ?? []"
        :is-loading="summaryQuery.isPending.value"
        :item-label="meta.itemLabel"
        hide-pagination
      >
        <template #empty>
          <DataTableEmpty :message="meta.emptyMessage" />
        </template>
      </DataTable>

      <DataTable
        v-else
        mobile="cards"
        :columns="myReportCardAchievementColumns"
        :data="data?.achievements ?? []"
        :is-loading="summaryQuery.isPending.value"
        :item-label="meta.itemLabel"
        hide-pagination
      >
        <template #empty>
          <DataTableEmpty :message="meta.emptyMessage" />
        </template>
      </DataTable>

      <Card
        v-if="noteLabel && noteText"
        gap="none"
      >
        <CardHeader standard>
          <CardTitle size="md">{{ noteLabel }}</CardTitle>
        </CardHeader>
        <CardContent variant="standard">
          <p class="whitespace-pre-wrap text-control">{{ noteText }}</p>
        </CardContent>
      </Card>
    </template>
  </PageCard>
</template>
