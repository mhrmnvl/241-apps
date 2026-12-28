<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import {
  activeFilter,
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { createIncomingColumns } from '../components/incomingColumns'
import IncomingFilterControls from '../components/IncomingFilterControls.vue'
import IncomingFormDialog from '../components/IncomingFormDialog.vue'
import { useIncomingLetters } from '../composables/useIncomingLetters'
import { useIncomingListDialogs } from '../composables/useIncomingListDialogs'
import type { IncomingLetter } from '../types'
import {
  DISPOSITION_FILTER_LABELS,
  INCOMING_URGENCY_LABELS,
} from '../schemas/incomingSchemas'

const router = useRouter()
const list = useIncomingLetters()
const dialogs = useIncomingListDialogs(list)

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

const activeFilters = computed(() => [
  ...activeFilter('Tahun', list.yearFilter, (year) => year),
  ...activeFilter('Sifat', list.urgencyFilter, INCOMING_URGENCY_LABELS),
  ...activeFilter(
    'Disposisi',
    list.dispositionStatusFilter,
    DISPOSITION_FILTER_LABELS,
  ),
])
</script>

<template>
  <PageCard title="Surat Masuk">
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

    <ServiceUnavailable
      v-if="list.isError.value"
      subject="Daftar surat masuk"
      message="Terjadi gangguan saat mengambil arsip surat masuk."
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
      item-label="surat masuk"
      :active-filters="activeFilters"
      @update:page="list.setPage"
      @update:page-size="list.setPageSize"
      @update:sort="list.setSort"
      @row-click="openLetter"
    >
      <template #filters>
        <IncomingFilterControls
          v-model:year-filter="list.yearFilter.value"
          v-model:urgency-filter="list.urgencyFilter.value"
          v-model:disposition-status-filter="list.dispositionStatusFilter.value"
          :year-options="list.yearOptions.value"
        />
      </template>

      <template #search>
        <SearchInput
          :model-value="list.search.value"
          label="Cari nomor, perihal, atau pengirim"
          @update:model-value="(val) => list.setSearch(val ?? '')"
        />
      </template>

      <template #empty>
        <DataTableEmpty
          :message="
            activeFilters.length || list.search.value
              ? 'Tidak ada surat masuk yang sesuai dengan filter.'
              : 'Belum ada surat masuk yang tercatat.'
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
  </PageCard>
</template>
