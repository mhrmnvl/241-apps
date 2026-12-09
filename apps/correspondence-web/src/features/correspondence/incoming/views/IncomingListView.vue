<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Filter, Plus, RefreshCw } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import CorrespondenceFilterDialog from '@/shared/components/CorrespondenceFilterDialog.vue'
import CorrespondencePageCard from '@/shared/components/CorrespondencePageCard.vue'
import { createIncomingColumns } from '../components/incomingColumns'
import IncomingFilterControls from '../components/IncomingFilterControls.vue'
import IncomingFormDialog from '../components/IncomingFormDialog.vue'
import { useIncomingLetters } from '../composables/useIncomingLetters'
import { useIncomingListDialogs } from '../composables/useIncomingListDialogs'
import type { IncomingLetter } from '../types'

const router = useRouter()
const list = useIncomingLetters()
const dialogs = useIncomingListDialogs(list)

const activeFiltersCount = computed(
  () =>
    [
      list.yearFilter.value !== 'ALL',
      list.urgencyFilter.value !== 'ALL',
      list.dispositionStatusFilter.value !== 'ALL',
    ].filter(Boolean).length,
)

const filterBindings = computed(() => ({
  yearFilter: list.yearFilter.value,
  yearOptions: list.yearOptions.value,
  urgencyFilter: list.urgencyFilter.value,
  dispositionStatusFilter: list.dispositionStatusFilter.value,
}))

function openLetter(letter: IncomingLetter): void {
  void router.push(`/incoming/${letter.id}`)
}

const columns = computed(() =>
  createIncomingColumns({
    canUpdate: list.canUpdate.value,
    canDelete: list.canDelete.value,
    onOpen: openLetter,
    onEdit: dialogs.openFormDialog,
    onDownload: (letter) => void list.downloadFile(letter),
    onDelete: (letter) => list.deleteMutation.mutateAsync(letter.id),
  }),
)
</script>

<template>
  <CorrespondencePageCard title="Surat Masuk">
    <template
      v-if="list.canCreate.value"
      #actions
    >
      <Button
        type="button"
        data-testid="add-incoming-button"
        @click="dialogs.openFormDialog(null)"
      >
        <Plus aria-hidden="true" />
        Tambah
      </Button>
    </template>

    <Alert
      v-if="list.isError.value"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat daftar surat masuk</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Terjadi gangguan saat mengambil arsip surat masuk.</span>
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
      item-label="surat masuk"
      @update:page="list.setPage"
      @update:page-size="list.setPageSize"
      @update:sort="list.setSort"
      @row-click="openLetter"
    >
      <template #filters>
        <IncomingFilterControls
          v-bind="filterBindings"
          inline
          @update:year-filter="list.setYearFilter"
          @update:urgency-filter="list.setUrgencyFilter"
          @update:disposition-status-filter="list.setDispositionStatusFilter"
        />
      </template>

      <template #header-right>
        <SearchInput
          :model-value="list.search.value"
          class="sm:w-44"
          label="Cari nomor, perihal, atau pengirim"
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
          label="Cari nomor, perihal, atau pengirim"
          @update:model-value="(val) => list.setSearch(val ?? '')"
        />
      </template>

      <template #empty>
        <DataTableEmpty
          :message="
            activeFiltersCount || list.search.value
              ? 'Tidak ada surat masuk yang sesuai dengan filter.'
              : 'Belum ada surat masuk yang tercatat.'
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
        v-model:open="dialogs.filterOpen.value"
        title="Filter Surat Masuk"
        description="Saring daftar surat masuk berdasarkan tahun, sifat, dan status disposisi."
        @reset="list.resetFilters"
      >
        <IncomingFilterControls
          v-bind="filterBindings"
          @update:year-filter="list.setYearFilter"
          @update:urgency-filter="list.setUrgencyFilter"
          @update:disposition-status-filter="list.setDispositionStatusFilter"
        />
      </CorrespondenceFilterDialog>

      <IncomingFormDialog
        v-model:open="dialogs.formDialogOpen.value"
        :editing="dialogs.editingLetter.value"
        :submitting="dialogs.isSubmitting.value"
        :error-message="dialogs.formError.value"
        :can-upload-file="list.canUpdate.value"
        @create="dialogs.handleCreateSubmit"
        @update="dialogs.handleUpdateSubmit"
      />
    </template>
  </CorrespondencePageCard>
</template>
