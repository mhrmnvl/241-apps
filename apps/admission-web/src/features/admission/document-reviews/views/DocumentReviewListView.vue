<script setup lang="ts">
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  queryEnum,
  queryInt,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { useQuery } from '@tanstack/vue-query'
import { computed, useId, watch } from 'vue'
import { useRouter } from 'vue-router'
import { extractAdmissionError } from '@/shared/error'
import { admissionKeys } from '../../shared/queryKeys'
import { listWaves } from '../../waves/api/waveApi'
import { buildDocumentReviewColumns } from '../components/DocumentReviewColumns'
import DocumentReviewTabsBar from '../components/DocumentReviewTabsBar.vue'
import { useDocumentReviewList } from '../composables/useDocumentReviewList'
import type { DocumentReviewTab } from '../types'

const router = useRouter()
const waveId = useId()

const tab = useQueryState<DocumentReviewTab>(
  'tab',
  queryEnum(['waiting', 'revision', 'done'] as const, 'waiting'),
)
const search = useQueryState('search', queryString(''))
const waveFilter = useQueryState('waveId', queryString('ALL'))
const page = useQueryState('page', queryInt(1, 1))
const limit = useQueryState('limit', queryInt(10, 1))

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
  <div class="space-y-4 p-4 sm:p-6">
    <div>
      <h1 class="text-xl font-semibold">Verifikasi Berkas</h1>
      <p class="text-sm text-muted-foreground">
        Periksa berkas yang diunggah pendaftar dan kirim hasil verifikasi.
      </p>
    </div>

    <DocumentReviewTabsBar
      v-model="tab"
      :counts="counts"
    />

    <div
      v-if="loadError"
      role="alert"
      class="space-y-3 rounded-md border border-destructive/30 bg-destructive/5 p-4"
    >
      <p class="text-control text-destructive">{{ loadError }}</p>
      <Button
        variant="outline"
        size="sm"
        @click="queueQuery.refetch()"
      >
        Coba lagi
      </Button>
    </div>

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
      @update:page-size="
        (size) => {
          limit = size
          page = 1
        }
      "
    >
      <template #filters>
        <FloatingLabelField
          label="Gelombang"
          :for="waveId"
          class="w-44"
          floating
        >
          <Select v-model="waveFilter">
            <SelectTrigger
              :id="waveId"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="ALL">Semua</SelectItem>
              <SelectItem
                v-for="wave in wavesQuery.data.value?.data ?? []"
                :key="wave.id"
                :value="wave.id"
              >
                {{ wave.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </template>

      <template #header-right>
        <SearchInput
          :model-value="search"
          class="sm:w-48"
          label="Cari pendaftar"
          @update:model-value="search = $event ?? ''"
        />
      </template>
    </DataTable>
  </div>
</template>
