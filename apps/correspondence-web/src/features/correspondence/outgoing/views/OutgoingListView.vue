<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Hash, Plus, Upload } from '@lucide/vue'
import {
  activeFilter,
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { createOutgoingColumns } from '../components/outgoingColumns'
import OutgoingFilterControls from '../components/OutgoingFilterControls.vue'
import OutgoingListDialogs from '../components/OutgoingListDialogs.vue'
import { useOutgoingLetters } from '../composables/useOutgoingLetters'
import { useOutgoingListDialogs } from '../composables/useOutgoingListDialogs'
import type { OutgoingLetter } from '../types'
import { OUTGOING_STATUS_LABELS } from '../schemas/outgoingSchemas'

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

const activeFilters = computed(() => [
  ...activeFilter('Tahun', list.yearFilter, (year) => year),
  ...activeFilter('Kategori', list.categoryFilter, categoryLabel),
  ...activeFilter('Status', list.statusFilter, OUTGOING_STATUS_LABELS),
])
</script>

<template>
  <PageCard title="Surat Keluar">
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

    <ServiceUnavailable
      v-if="list.isError.value"
      subject="Daftar surat keluar"
      message="Terjadi gangguan saat mengambil arsip surat keluar."
      :retry="() => void list.refetch()"
    />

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
      :active-filters="activeFilters"
      @update:page="list.setPage"
      @update:page-size="list.setPageSize"
      @update:sort="list.setSort"
      @row-click="openLetter"
    >
      <template #filters>
        <OutgoingFilterControls
          v-model:year-filter="list.yearFilter.value"
          v-model:category-filter="list.categoryFilter.value"
          v-model:status-filter="list.statusFilter.value"
          :year-options="list.yearOptions.value"
          :categories="list.categories.value"
        />
      </template>

      <template #search>
        <SearchInput
          :model-value="list.search.value"
          label="Cari nomor, perihal, atau tujuan"
          @update:model-value="(val) => list.setSearch(val ?? '')"
        />
      </template>

      <template #empty>
        <DataTableEmpty
          :message="
            activeFilters.length || list.search.value
              ? 'Tidak ada surat keluar yang sesuai dengan filter.'
              : 'Belum ada surat keluar yang tercatat.'
          "
        >
          <Button
            v-if="activeFilters.length || list.search.value"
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
  </PageCard>
</template>
