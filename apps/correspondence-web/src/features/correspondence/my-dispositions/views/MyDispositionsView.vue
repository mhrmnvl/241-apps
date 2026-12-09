<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter, RefreshCw } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import DispositionStatusDialog from '@/features/correspondence/incoming/components/DispositionStatusDialog.vue'
import type { UpdateDispositionPayload } from '@/features/correspondence/incoming/types'
import { extractCorrespondenceError } from '@/shared/api/errorMessage'
import CorrespondenceFilterDialog from '@/shared/components/CorrespondenceFilterDialog.vue'
import CorrespondencePageCard from '@/shared/components/CorrespondencePageCard.vue'
import { createMyDispositionColumns } from '../components/myDispositionColumns'
import MyDispositionDetailDialog from '../components/MyDispositionDetailDialog.vue'
import MyDispositionFilterControls from '../components/MyDispositionFilterControls.vue'
import { useMyDispositions } from '../composables/useMyDispositions'
import type { MyDisposition } from '../types'

const list = useMyDispositions()

const filterOpen = ref(false)
const detailDialogOpen = ref(false)
const detailTarget = ref<MyDisposition | null>(null)
const statusDialogOpen = ref(false)
const statusTarget = ref<MyDisposition | null>(null)
const statusError = ref<string | null>(null)

const activeFiltersCount = computed(() =>
  list.statusFilter.value !== 'ALL' ? 1 : 0,
)

function openDetail(item: MyDisposition): void {
  detailTarget.value = item
  detailDialogOpen.value = true
  list.openScanPreview(item)
}

function handleDetailDialogToggle(open: boolean): void {
  detailDialogOpen.value = open
  if (!open) {
    detailTarget.value = null
    list.closeScanPreview()
  }
}

function openStatusDialog(item: MyDisposition): void {
  if (!list.canUpdateOwn.value) return
  statusTarget.value = item
  statusError.value = null
  statusDialogOpen.value = true
}

function openStatusFromDetail(item: MyDisposition): void {
  handleDetailDialogToggle(false)
  openStatusDialog(item)
}

function handleUpdateStatus(payload: {
  id: string
  data: UpdateDispositionPayload
}): void {
  statusError.value = null
  list.updateStatusMutation.mutate(
    {
      id: payload.id,
      payload: {
        status: payload.data.status,
        completionNote: payload.data.completionNote,
      },
    },
    {
      onSuccess: (updated) => {
        if (detailTarget.value?.id === updated.id) {
          detailTarget.value = updated
        }
        statusDialogOpen.value = false
      },
      onError: (error: unknown) => {
        statusError.value = extractCorrespondenceError(
          error,
          'Gagal memperbarui status disposisi.',
        )
      },
    },
  )
}

const columns = computed(() =>
  createMyDispositionColumns({
    canUpdateOwn: list.canUpdateOwn.value,
    onOpenDetail: openDetail,
    onOpenStatus: openStatusDialog,
    onDownload: (item) => void list.downloadIncomingFile(item),
  }),
)
</script>

<template>
  <CorrespondencePageCard title="Disposisi Saya">
    <Alert
      v-if="list.isError.value"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat daftar disposisi</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Terjadi gangguan saat mengambil data disposisi Anda.</span>
        <Button
          type="button"
          variant="outline"
          @click="() => void list.refetch()"
        >
          <RefreshCw aria-hidden="true" />
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="list.dispositions.value"
      :total-items="list.meta.value.total"
      :page="list.page.value"
      :page-size="list.pageSize.value"
      :sort="null"
      :is-loading="list.isLoading.value"
      :row-clickable="() => true"
      item-label="disposisi"
      @update:page="list.setPage"
      @update:page-size="list.setPageSize"
      @row-click="openDetail"
    >
      <template #filters>
        <MyDispositionFilterControls
          :status-filter="list.statusFilter.value"
          inline
          @update:status-filter="list.setStatusFilter"
        />
      </template>

      <template #header-right>
        <SearchInput
          :model-value="list.search.value"
          class="sm:w-48"
          label="Cari perihal, pengirim, atau instruksi"
          @update:model-value="(val) => list.setSearch(val ?? '')"
        />
      </template>

      <template #mobile-filter>
        <Button
          type="button"
          variant="outline"
          class="relative shrink-0"
          @click="filterOpen = true"
        >
          <Filter aria-hidden="true" />
          Filter
          <span
            v-if="activeFiltersCount"
            class="absolute -top-1.5 -right-1.5 flex size-4 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
          >
            {{ activeFiltersCount }}
          </span>
        </Button>
      </template>

      <template #mobile-toolbar>
        <SearchInput
          :model-value="list.search.value"
          class="w-full"
          label="Cari perihal, pengirim, atau instruksi"
          @update:model-value="(val) => list.setSearch(val ?? '')"
        />
      </template>

      <template #empty>
        <DataTableEmpty
          :message="
            activeFiltersCount || list.search.value
              ? 'Tidak ada disposisi yang sesuai dengan filter.'
              : 'Belum ada disposisi yang ditugaskan kepada Anda.'
          "
        >
          <Button
            v-if="activeFiltersCount || list.search.value"
            type="button"
            variant="outline"
            @click="list.resetFilters"
          >
            Atur Ulang Filter
          </Button>
        </DataTableEmpty>
      </template>
    </DataTable>

    <template #dialogs>
      <CorrespondenceFilterDialog
        v-model:open="filterOpen"
        title="Filter Disposisi Saya"
        description="Saring daftar disposisi berdasarkan status tindak lanjut."
        @reset="list.resetFilters"
      >
        <MyDispositionFilterControls
          :status-filter="list.statusFilter.value"
          @update:status-filter="list.setStatusFilter"
        />
      </CorrespondenceFilterDialog>

      <MyDispositionDetailDialog
        :open="detailDialogOpen"
        :disposition="detailTarget"
        :can-update-own="list.canUpdateOwn.value"
        :scan-url="list.scanUrl.value"
        :scan-loading="list.scanLoading.value"
        :scan-error="Boolean(list.scanError.value)"
        @update:open="handleDetailDialogToggle"
        @reload-scan="() => void list.reloadScan()"
        @download="(item) => void list.downloadIncomingFile(item)"
        @update-status="openStatusFromDetail"
      />

      <DispositionStatusDialog
        v-model:open="statusDialogOpen"
        :disposition="statusTarget"
        :submitting="list.updateStatusMutation.isPending.value"
        :error-message="statusError"
        @submit="handleUpdateStatus"
      />
    </template>
  </CorrespondencePageCard>
</template>
