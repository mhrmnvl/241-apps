<script setup lang="ts">
import { ATTENDANCE_STATUS_LABELS as LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { useQuery } from '@tanstack/vue-query'
import { AlertCircle } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { raporApi } from '../api/raporApi'
import {
  myRaporAbsenceColumns,
  myRaporAchievementColumns,
  myRaporCocurricularColumns,
  myRaporExtracurricularColumns,
  myRaporPersonalityColumns,
  type MyAbsenceRow,
} from '../components/myRaporExtraColumns'
import { raporKeys } from '../queryKeys'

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
  queryKey: raporKeys.myLearningSummary(),
  queryFn: () => raporApi.getMyLearningSummary(),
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
const errorMessage = computed(() =>
  summaryQuery.error.value
    ? readServiceError(
        summaryQuery.error.value,
        'Gagal memuat data hasil belajar.',
      )
    : null,
)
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">{{ meta.title }}</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <Alert
          v-if="errorMessage"
          variant="destructive"
        >
          <AlertCircle />
          <AlertDescription>{{ errorMessage }}</AlertDescription>
        </Alert>

        <template v-else>
          <DataTable
            v-if="section === 'absence'"
            mobile="cards"
            :columns="myRaporAbsenceColumns"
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
            :columns="myRaporPersonalityColumns"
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
            :columns="myRaporExtracurricularColumns"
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
            :columns="myRaporCocurricularColumns"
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
            :columns="myRaporAchievementColumns"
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
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
