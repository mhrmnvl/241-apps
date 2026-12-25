<script setup lang="ts">
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { useRouteCategory } from '@/features/exam-shared/useRouteCategory'
import { sessionStatusLabel } from '@/features/exam-schedule/types'
import { buildGradingSessionColumns } from '../components/gradingColumns'
import { useSortedGradingSessions } from '../composables/useGradingLists'

const STATUS_OPTIONS = [
  { value: 'ALL', label: 'Semua' },
  ...(['SUBMITTED', 'EXPIRED', 'GRADED'] as const).map((value) => ({
    value,
    label: sessionStatusLabel(value),
  })),
]

const route = useRoute()
const router = useRouter()
const scheduleId = computed(() => String(route.params.scheduleId ?? ''))
const { sectionPrefix } = useRouteCategory()
const gradingBaseHref = computed(() => `${sectionPrefix.value}/grading`)
const backLabel = computed(() =>
  typeof route.query.event === 'string' && route.query.event !== ''
    ? 'Kembali ke daftar kelas'
    : 'Kembali ke Penilaian Ujian',
)
const backHref = computed(() => {
  const event = route.query.event
  const subject = route.query.subject
  const grade = route.query.grade
  if (typeof event !== 'string' || event === '') {
    return gradingBaseHref.value
  }
  const base = `${gradingBaseHref.value}/period/${event}`
  if (typeof subject !== 'string' || subject === '') return base
  const subjectHref = `${base}/${subject}`
  return typeof grade === 'string' && grade !== ''
    ? `${subjectHref}/${grade}`
    : subjectHref
})
const examTitle = computed(() =>
  typeof route.query.title === 'string' && route.query.title !== ''
    ? route.query.title
    : 'Daftar Siswa',
)
const status = ref('ALL')
const page = ref(1)
const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)

useBreadcrumbs(() => [
  { title: 'Penilaian Ujian', href: gradingBaseHref.value },
  { title: examTitle.value },
])

const { sessions, loading, listError, refresh } = useSortedGradingSessions(
  scheduleId,
  status,
)

watch(status, () => (page.value = 1), { flush: 'sync' })

function openSession(session: { sessionId?: string | null }) {
  if (session.sessionId == null) return
  void router.push({
    path: `${gradingBaseHref.value}/${scheduleId.value}/${session.sessionId}`,
    query: route.query,
  })
}

const columns = computed(() =>
  buildGradingSessionColumns({
    onOpen: openSession,
  }),
)

function changePageSize(size: number) {
  pageSize.value = size
  page.value = 1
}
</script>

<template>
  <PageCard
    :title="examTitle"
    :back-label="backLabel"
    @back="router.push(backHref)"
  >
    <ServiceUnavailable
      v-if="listError"
      :message="listError"
      :retry="() => void refresh()"
    />
    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="sessions"
      :page="page"
      :page-size="pageSize"
      :is-loading="loading"
      item-label="siswa"
      @row-click="openSession"
      @update:page="page = $event"
      @update:page-size="changePageSize"
    >
      <template #filters>
        <SelectFilter
          v-model="status"
          label="Status"
          :options="STATUS_OPTIONS"
        />
      </template>
      <template #empty>
        <DataTableEmpty
          :message="
            status !== 'ALL'
              ? 'Tidak ada siswa yang cocok dengan filter.'
              : 'Belum ada siswa yang mengerjakan ujian ini.'
          "
        />
      </template>
    </DataTable>
  </PageCard>
</template>
