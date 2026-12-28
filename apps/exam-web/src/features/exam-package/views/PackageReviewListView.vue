<script setup lang="ts">
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { storeToRefs } from 'pinia'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import PackageFilterFields from '../components/PackageFilterFields.vue'
import PackageHistoryDialog from '../components/PackageHistoryDialog.vue'
import { buildReviewColumns } from '../components/reviewPackageColumns'
import { usePackageList } from '../composables/usePackageList'
import { examPackageService } from '../services/examPackageService'
import { useExamPackageStore } from '../stores/examPackageStore'
import type { ExamPackageSummary } from '../types'

const router = useRouter()
const store = useExamPackageStore()
const { subjectOptions, gradeOptions } = storeToRefs(store)

const search = ref('')
const subjectId = ref('ALL')
const gradeId = ref('ALL')
const status = ref('SUBMITTED')
const page = ref(1)
const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
const historyTarget = ref<ExamPackageSummary | null>(null)

useBreadcrumbs(() => [
  { title: 'Bank Soal', href: '#' },
  { title: 'Persetujuan Paket' },
])

const { packages, totalItems, loading, listError, filtersPending, refresh } =
  usePackageList({ search, subjectId, gradeId, status }, page, pageSize)

watch([search, subjectId, gradeId], () => (page.value = 1), { flush: 'sync' })

const hasActiveFilter = computed(
  () =>
    search.value.trim() !== '' ||
    subjectId.value !== 'ALL' ||
    gradeId.value !== 'ALL',
)
const changePageSize = (size: number) => {
  pageSize.value = size
  page.value = 1
}
const openPackage = (pkg: ExamPackageSummary) =>
  void router.push(`/exam/package-approvals/${pkg.id}`)

const columns = computed(() =>
  buildReviewColumns({
    subjectName: store.subjectName,
    gradeName: store.gradeName,
    onOpen: openPackage,
    onHistory: (pkg) => (historyTarget.value = pkg),
  }),
)

onMounted(() => examPackageService.loadReferences())
</script>

<template>
  <PageCard title="Persetujuan Paket">
    <ServiceUnavailable
      v-if="listError"
      :message="listError"
      :retry="() => void refresh()"
    />
    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="filtersPending ? [] : packages"
      :page="page"
      :page-size="pageSize"
      :total-items="totalItems"
      :is-loading="loading || filtersPending"
      item-label="paket"
      @row-click="openPackage"
      @update:page="page = $event"
      @update:page-size="changePageSize"
    >
      <template #filters>
        <PackageFilterFields
          v-model:subject-id="subjectId"
          v-model:grade-id="gradeId"
          v-model:status="status"
          hide-status
          :subjects="subjectOptions"
          :grades="gradeOptions"
        />
      </template>
      <template #search>
        <SearchInput
          v-model="search"
          label="Cari paket"
        />
      </template>
      <template #empty>
        <DataTableEmpty
          :message="
            hasActiveFilter
              ? 'Tidak ada paket yang cocok dengan filter.'
              : 'Tidak ada paket yang menunggu tinjauan.'
          "
        />
      </template>
    </DataTable>

    <template #dialogs>
      <PackageHistoryDialog
        v-if="historyTarget"
        :open="true"
        :pkg="historyTarget"
        :subject-name="store.subjectName(historyTarget.subjectId)"
        :grade-name="store.gradeName(historyTarget.gradeId)"
        @update:open="(value: boolean) => !value && (historyTarget = null)"
      />
    </template>
  </PageCard>
</template>
