<script setup lang="ts">
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  queryEnum,
  queryInt,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { useQuery } from '@tanstack/vue-query'
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { extractAdmissionError } from '@/shared/error'
import AdmissionFilterDialog from '../../shared/components/AdmissionFilterDialog.vue'
import AdmissionLoadError from '../../shared/components/AdmissionLoadError.vue'
import AdmissionMobileFilterButton from '../../shared/components/AdmissionMobileFilterButton.vue'
import WaveFilterSelect from '../../shared/components/WaveFilterSelect.vue'
import { admissionKeys } from '../../shared/queryKeys'
import { listWaves } from '../../waves/api/waveApi'
import { buildDocumentReviewColumns } from '../components/DocumentReviewColumns'
import DocumentReviewTabsBar from '../components/DocumentReviewTabsBar.vue'
import { useDocumentReviewList } from '../composables/useDocumentReviewList'
import type { DocumentReviewTab } from '../types'

const router = useRouter()

const tab = useQueryState<DocumentReviewTab>(
  'tab',
  queryEnum(['waiting', 'revision', 'done'] as const, 'waiting'),
)
const search = useQueryState('search', queryString(''))
const waveFilter = useQueryState('waveId', queryString('ALL'))
const page = useQueryState('page', queryInt(1, 1))
const limit = useQueryState('limit', queryInt(50, 1))
const filterOpen = ref(false)
const activeFilterCount = computed(() => (waveFilter.value !== 'ALL' ? 1 : 0))

watch([tab, search, waveFilter], () => {
  page.value = 1
})

const queryParams = computed(() => ({
  tab: tab.value,
  search: search.value.trim() || undefined,
  waveId: waveFilter.value === 'ALL' ? undefined : waveFilter.value,
  page: page.value,
  limit: limit.value,
}))

const queueQuery = useDocumentReviewList(queryParams)

const wavesQuery = useQuery({
  queryKey: admissionKeys.waves.list({ limit: 100 }),
  queryFn: () => listWaves({ limit: 100 }),
  staleTime: 60_000,
})

const counts = computed(
  () =>
    queueQuery.data.value?.meta.counts ?? {
      waiting: 0,
      revision: 0,
      done: 0,
    },
)

const columns = computed(() =>
  buildDocumentReviewColumns({
    tab: tab.value,
    onOpen: (applicationId) => {
      void router.push(`/admin/document-reviews/${applicationId}`)
    },
  }),
)

const loadError = computed(() =>
  queueQuery.isError.value
    ? extractAdmissionError(
        queueQuery.error.value,
        'Gagal memuat antrean verifikasi berkas.',
      )
    : null,
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Verifikasi Berkas</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <DocumentReviewTabsBar
          v-model="tab"
          :counts="counts"
        />
        <AdmissionLoadError
          v-if="loadError"
          :message="loadError"
          @retry="queueQuery.refetch()"
        />
        <DataTable
          v-else
          :columns="columns"
          :data="queueQuery.data.value?.data ?? []"
          :total-items="queueQuery.data.value?.meta.total ?? 0"
          :page="page"
          :page-size="limit"
          :is-loading="queueQuery.isLoading.value"
          mobile="cards"
          item-label="pendaftar"
          @update:page="page = $event"
          @update:page-size="(size) => ((limit = size), (page = 1))"
        >
          <template #filters>
            <WaveFilterSelect
              v-model="waveFilter"
              :waves="wavesQuery.data.value?.data ?? []"
            />
          </template>
          <template #header-right>
            <SearchInput
              :model-value="search"
              class="sm:w-48"
              label="Cari pendaftar"
              @update:model-value="search = $event ?? ''"
            />
          </template>
          <template #mobile-toolbar>
            <SearchInput
              :model-value="search"
              class="w-full"
              label="Cari pendaftar"
              @update:model-value="search = $event ?? ''"
            />
          </template>
          <template #mobile-filter>
            <AdmissionMobileFilterButton
              :active-count="activeFilterCount"
              @click="filterOpen = true"
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <AdmissionFilterDialog
      v-model:open="filterOpen"
      title="Filter Verifikasi Berkas"
      description="Saring antrean verifikasi berkas berdasarkan gelombang."
      :active-count="activeFilterCount"
      @reset="waveFilter = 'ALL'"
    >
      <WaveFilterSelect
        v-model="waveFilter"
        :waves="wavesQuery.data.value?.data ?? []"
        full-width
      />
    </AdmissionFilterDialog>
  </div>
</template>
