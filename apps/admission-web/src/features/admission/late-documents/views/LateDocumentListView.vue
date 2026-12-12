<script setup lang="ts">
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  queryEnum,
  queryInt,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { computed, ref, watch } from 'vue'
import { extractAdmissionError } from '@/shared/error'
import FilePreviewDialog from '../../shared/components/FilePreviewDialog.vue'
import { useFilePreview } from '../../shared/composables/useFilePreview'
import { buildLateDocumentColumns } from '../components/LateDocumentColumns'
import LateDocumentDecisionDialog from '../components/LateDocumentDecisionDialog.vue'
import LateDocumentFilterControls from '../components/LateDocumentFilterControls.vue'
import LateDocumentSummaryTiles from '../components/LateDocumentSummaryTiles.vue'
import LateDocumentUploadDialog from '../components/LateDocumentUploadDialog.vue'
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
const limit = useQueryState('limit', queryInt(10, 1))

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
  if (!uploadRow.value) return
  const ok = await upload(
    uploadRow.value.applicationId,
    uploadRow.value.documentTypeId,
    file,
  )
  if (ok) uploadRow.value = null
}

async function handleApprove(): Promise<void> {
  if (!decideRow.value?.documentId) return
  const ok = await decide(
    decideRow.value.applicationId,
    decideRow.value.documentId,
    'APPROVED',
  )
  if (ok) decideRow.value = null
}

async function handleReject(note: string): Promise<void> {
  if (!decideRow.value?.documentId) return
  const ok = await decide(
    decideRow.value.applicationId,
    decideRow.value.documentId,
    'REJECTED',
    note,
  )
  if (ok) decideRow.value = null
}

const columns = computed(() =>
  buildLateDocumentColumns({
    canUpload: canUpload.value,
    canVerify: canVerify.value,
    onOpenFile: openFile,
    onUpload: (row) => {
      uploadRow.value = row
    },
    onDecide: (row) => {
      decideRow.value = row
    },
  }),
)

const loadError = computed(() =>
  listQuery.isError.value
    ? extractAdmissionError(
        listQuery.error.value,
        'Gagal memuat daftar berkas susulan.',
      )
    : null,
)
</script>

<template>
  <div class="space-y-4 p-4 sm:p-6">
    <div>
      <h1 class="text-xl font-semibold">Berkas Susulan</h1>
      <p class="text-sm text-muted-foreground">
        Pantau dan periksa berkas yang menyusul setelah mendaftar.
      </p>
      <p
        v-if="meta?.year"
        class="mt-1 text-xs text-muted-foreground"
      >
        Tahun ajaran {{ meta.year.name ?? '-' }}
      </p>
    </div>

    <LateDocumentSummaryTiles
      :counts="counts"
      :dates-missing="meta?.datesMissing ?? []"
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
        @click="listQuery.refetch()"
      >
        Coba lagi
      </Button>
    </div>

    <DataTable
      v-else
      :columns="columns"
      :data="listQuery.data.value?.data ?? []"
      :total-items="meta?.total ?? 0"
      :page="page"
      :page-size="limit"
      :is-loading="listQuery.isLoading.value"
      mobile="cards"
      item-label="berkas susulan"
      @update:page="page = $event"
      @update:page-size="
        (size) => {
          limit = size
          page = 1
        }
      "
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
    </DataTable>

    <LateDocumentUploadDialog
      :row="uploadRow"
      :saving="acting"
      @close="uploadRow = null"
      @upload="handleUpload"
    />

    <LateDocumentDecisionDialog
      :row="decideRow"
      :saving="acting"
      @close="decideRow = null"
      @approve="handleApprove"
      @reject="handleReject"
      @open-file="decideRow && openFile(decideRow)"
    />

    <FilePreviewDialog
      v-model:open="preview.open.value"
      :file="preview.file.value"
    />
  </div>
</template>
