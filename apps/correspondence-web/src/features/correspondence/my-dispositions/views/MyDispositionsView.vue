<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { Filter } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  FilterDialog,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import DispositionStatusDialog from '@/features/correspondence/incoming/components/DispositionStatusDialog.vue'
import type { UpdateDispositionPayload } from '@/features/correspondence/incoming/types'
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
        statusError.value = readServiceError(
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
  <PageCard title="Disposisi Saya">
    <ServiceUnavailable
      v-if="list.isError.value"
      subject="Daftar disposisi"
      message="Terjadi gangguan saat mengambil data disposisi Anda."
      :retry="() => void list.refetch()"
    />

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
      <FilterDialog
        v-model:open="filterOpen"
        title="Filter Disposisi Saya"
        description="Saring daftar disposisi berdasarkan status tindak lanjut."
        @reset="list.resetFilters"
      >
        <MyDispositionFilterControls
          :status-filter="list.statusFilter.value"
          @update:status-filter="list.setStatusFilter"
        />
      </FilterDialog>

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
  </PageCard>
</template>
