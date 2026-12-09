<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Filter, Hash, Plus, RefreshCw, Upload } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import CorrespondencePageCard from '@/shared/components/CorrespondencePageCard.vue'
import { createOutgoingColumns } from '../components/outgoingColumns'
import OutgoingFilterControls from '../components/OutgoingFilterControls.vue'
import OutgoingListDialogs from '../components/OutgoingListDialogs.vue'
import { useOutgoingLetters } from '../composables/useOutgoingLetters'
import { useOutgoingListDialogs } from '../composables/useOutgoingListDialogs'
import type { OutgoingLetter } from '../types'

const router = useRouter()
const list = useOutgoingLetters()

const dialogs = useOutgoingListDialogs({
  router,
  reserve: (payload) => list.reserveMutation.mutateAsync(payload),
  createExternal: (input) => list.createExternalMutation.mutateAsync(input),
  uploadArchive: (input) => list.uploadArchiveMutation.mutateAsync(input),
  voidLetter: (input) => list.voidMutation.mutateAsync(input),
  duplicate: (id) => list.duplicateMutation.mutateAsync(id),
})

const categoriesById = computed(
  () => new Map(list.categories.value.map((cat) => [cat.id, cat])),
)

function categoryLabel(categoryId: string): string {
  const cat = categoriesById.value.get(categoryId)
  return cat ? `${cat.code} — ${cat.name}` : '-'
}

const activeFiltersCount = computed(() => {
  let count = 0
  if (list.yearFilter.value !== 'ALL') count += 1
  if (list.categoryFilter.value !== 'ALL') count += 1
  if (list.statusFilter.value !== 'ALL') count += 1
  return count
})

function openLetter(letter: OutgoingLetter): void {
  void router.push(`/outgoing/${letter.id}`)
}

const columns = computed(() =>
  createOutgoingColumns({
    canCreate: list.canCreate.value,
    canUpdate: list.canUpdate.value,
    canDelete: list.canDelete.value,
    canVoid: list.canVoid.value,
    categoryLabel,
    onOpen: openLetter,
    onPrint: (letter) => void router.push(`/outgoing/${letter.id}/print`),
    onIssue: (letter) => list.issueMutation.mutate(letter.id),
    onDownloadArchive: (letter) => void list.downloadArchive(letter),
    onUploadScan: dialogs.openUploadScanDialog,
    onDuplicate: (letter) => void dialogs.handleDuplicate(letter),
    onVoid: dialogs.openVoidDialog,
    onDelete: (letter) => list.deleteMutation.mutateAsync(letter.id),
  }),
)
</script>

<template>
  <CorrespondencePageCard title="Surat Keluar">
    <template
      v-if="list.canCreate.value"
      #actions
    >
      <div class="flex flex-wrap items-center gap-2">
        <Button
          type="button"
          data-testid="add-outgoing-button"
          @click="() => void router.push('/outgoing/new')"
        >
          <Plus aria-hidden="true" />
          Tambah
        </Button>
        <Button
          type="button"
          variant="outline"
          data-testid="reserve-number-button"
          @click="dialogs.openReserveDialog"
        >
          <Hash aria-hidden="true" />
          Reservasi Nomor
        </Button>
        <Button
          type="button"
          variant="outline"
          data-testid="external-upload-button"
          @click="dialogs.openExternalDialog"
        >
          <Upload aria-hidden="true" />
          Arsip Eksternal
        </Button>
      </div>
    </template>

    <Alert
      v-if="list.isError.value"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat daftar surat keluar</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Terjadi gangguan saat mengambil arsip surat keluar.</span>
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
      :data="list.letters.value"
      :total-items="list.meta.value.total"
      :page="list.page.value"
      :page-size="list.pageSize.value"
      :sort="list.sort.value"
      :is-loading="list.isLoading.value"
      :row-clickable="() => true"
      item-label="surat keluar"
      @update:page="list.setPage"
      @update:page-size="list.setPageSize"
      @update:sort="list.setSort"
      @row-click="openLetter"
    >
      <template #filters>
        <OutgoingFilterControls
          :year-filter="list.yearFilter.value"
          :year-options="list.yearOptions.value"
          :category-filter="list.categoryFilter.value"
          :categories="list.categories.value"
          :status-filter="list.statusFilter.value"
          inline
          @update:year-filter="list.setYearFilter"
          @update:category-filter="list.setCategoryFilter"
          @update:status-filter="list.setStatusFilter"
        />
      </template>

      <template #header-right>
        <SearchInput
          :model-value="list.search.value"
          class="sm:w-44"
          label="Cari nomor, perihal, atau tujuan"
          @update:model-value="(val) => list.setSearch(val ?? '')"
        />
      </template>

      <template #mobile-filter>
        <Button
          type="button"
          variant="outline"
          class="relative shrink-0"
          @click="dialogs.filterOpen.value = true"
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
          label="Cari nomor, perihal, atau tujuan"
          @update:model-value="(val) => list.setSearch(val ?? '')"
        />
      </template>

      <template #empty>
        <DataTableEmpty
          :message="
            activeFiltersCount || list.search.value
              ? 'Tidak ada surat keluar yang sesuai dengan filter.'
              : 'Belum ada surat keluar yang tercatat.'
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
      <OutgoingListDialogs
        :list="list"
        :dialogs="dialogs"
      />
    </template>
  </CorrespondencePageCard>
</template>
