<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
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
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { computed, ref, watch } from 'vue'
import AdmissionLoadError from '../../shared/components/AdmissionLoadError.vue'
import AdmissionMobileFilterButton from '../../shared/components/AdmissionMobileFilterButton.vue'
import { useFilePreview } from '../../shared/composables/useFilePreview'
import { buildLateDocumentColumns } from '../components/LateDocumentColumns'
import LateDocumentDialogs from '../components/LateDocumentDialogs.vue'
import LateDocumentFilterControls from '../components/LateDocumentFilterControls.vue'
import LateDocumentSummaryTiles from '../components/LateDocumentSummaryTiles.vue'
import { useLateDocumentList } from '../composables/useLateDocumentList'
import type { LateDocumentRowDto, LateDocumentStateFilter } from '../types'

const { can } = useRoleGuard()
const preview = useFilePreview()
const canUpload = computed(() => can('admission-late-documents.upload'))
const canVerify = computed(() => can('admission-late-documents.verify'))

const stateFilter = useQueryState<LateDocumentStateFilter>(
  'state',
  queryEnum(
    ['OPEN', 'MISSING', 'PENDING', 'REJECTED', 'APPROVED'] as const,
    'OPEN',
  ),
)
const typeFilter = useQueryState('documentTypeId', queryString('ALL'))
const waveFilter = useQueryState('waveId', queryString('ALL'))
const search = useQueryState('search', queryString(''))
const page = useQueryState('page', queryInt(1, 1))
const limit = useQueryState('limit', queryPageSize())
const filterOpen = ref(false)
const activeFilterCount = computed(
  () =>
    (stateFilter.value !== 'OPEN' ? 1 : 0) +
    (typeFilter.value !== 'ALL' ? 1 : 0) +
    (waveFilter.value !== 'ALL' ? 1 : 0),
)

watch([stateFilter, typeFilter, waveFilter, search], () => {
  page.value = 1
})

const queryParams = computed(() => ({
  state: stateFilter.value,
  documentTypeId: typeFilter.value === 'ALL' ? undefined : typeFilter.value,
  waveId: waveFilter.value === 'ALL' ? undefined : waveFilter.value,
  search: search.value.trim() || undefined,
  page: page.value,
  limit: limit.value,
}))

const { listQuery, waves, lateTypes, acting, upload, decide } =
  useLateDocumentList(queryParams)

const meta = computed(() => listQuery.data.value?.meta ?? null)
const counts = computed(
  () => meta.value?.counts ?? { onTime: 0, late: 0, overdue: 0, complete: 0 },
)

const uploadRow = ref<LateDocumentRowDto | null>(null)
const decideRow = ref<LateDocumentRowDto | null>(null)

function openFile(row: LateDocumentRowDto): void {
  if (!row.fileId) return
  preview.show({
    id: row.fileId,
    originalName: row.fileName ?? row.documentTypeName,
    mimeType: row.fileMimeType ?? '',
  })
}

async function handleUpload(file: File): Promise<void> {
  const row = uploadRow.value
  if (row && (await upload(row.applicationId, row.documentTypeId, file))) {
    uploadRow.value = null
  }
}

async function handleDecide(
  status: 'APPROVED' | 'REJECTED',
  note?: string,
): Promise<void> {
  const row = decideRow.value
  if (
    row?.documentId &&
    (await decide(row.applicationId, row.documentId, status, note))
  ) {
    decideRow.value = null
  }
}

const columns = computed(() =>
  buildLateDocumentColumns({
    canUpload: canUpload.value,
    canVerify: canVerify.value,
    onOpenFile: openFile,
    onUpload: (row) => (uploadRow.value = row),
    onDecide: (row) => (decideRow.value = row),
  }),
)

const loadError = computed(() =>
  listQuery.isError.value
    ? readServiceError(
        listQuery.error.value,
        'Gagal memuat daftar berkas susulan.',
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
        <CardTitle size="lg">Berkas Susulan</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <LateDocumentSummaryTiles
          :counts="counts"
          :dates-missing="meta?.datesMissing ?? []"
          :year-name="meta?.year?.name ?? null"
        />
        <AdmissionLoadError
          v-if="loadError"
          :message="loadError"
          @retry="listQuery.refetch()"
        />
        <Card
          v-else
          gap="none"
          class="shrink-0"
        >
          <CardHeader standard>
            <CardTitle size="md">Daftar Berkas Susulan</CardTitle>
          </CardHeader>
          <CardContent variant="standard">
            <DataTable
              :columns="columns"
              :data="listQuery.data.value?.data ?? []"
              :total-items="meta?.total ?? 0"
              :page="page"
              :page-size="limit"
              :is-loading="listQuery.isLoading.value"
              mobile="cards"
              item-label="berkas susulan"
              @update:page="page = $event"
              @update:page-size="(size) => ((limit = size), (page = 1))"
            >
              <template #filters>
                <LateDocumentFilterControls
                  v-model:state-filter="stateFilter"
                  v-model:type-filter="typeFilter"
                  v-model:wave-filter="waveFilter"
                  :late-types="lateTypes"
                  :waves="waves"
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
        </Card>
      </CardContent>
      <CardFooter plain />
    </Card>

    <LateDocumentDialogs
      v-model:filter-open="filterOpen"
      v-model:state-filter="stateFilter"
      v-model:type-filter="typeFilter"
      v-model:wave-filter="waveFilter"
      v-model:preview-open="preview.open.value"
      :active-filter-count="activeFilterCount"
      :late-types="lateTypes"
      :waves="waves"
      :upload-row="uploadRow"
      :decide-row="decideRow"
      :acting="acting"
      :preview-file="preview.file.value"
      @reset-filters="
        ((stateFilter = 'OPEN'), (typeFilter = 'ALL'), (waveFilter = 'ALL'))
      "
      @close-upload="uploadRow = null"
      @upload="handleUpload"
      @close-decide="decideRow = null"
      @approve="handleDecide('APPROVED')"
      @reject="handleDecide('REJECTED', $event)"
      @open-file="decideRow && openFile(decideRow)"
    />
  </div>
</template>
