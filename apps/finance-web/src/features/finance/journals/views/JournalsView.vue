<script setup lang="ts">
import { FilterDialog, PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import { Plus } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import JournalDetailDialog from '../components/JournalDetailDialog.vue'
import JournalFilterFields from '../components/JournalFilterFields.vue'
import JournalsTable from '../components/JournalsTable.vue'
import ManualJournalDialog from '../components/ManualJournalDialog.vue'
import ReverseJournalDialog from '../components/ReverseJournalDialog.vue'
import { createJournalColumns } from '../components/journalColumns'
import { useJournals } from '../composables/useJournals'
import { useJournalsDialogs } from '../composables/useJournalsDialogs'

const {
  canManageJournals,
  page,
  pageSize,
  sort,
  sourceTypeFilter,
  statusFilter,
  fundFilter,
  accountFilter,
  dateRange,
  activeFiltersCount,
  resetFilters,
  journals,
  totalItems,
  isPending,
  isError,
  refetch,
  accounts,
  cashAccounts,
  funds,
  postManualMutation,
  reverseMutation,
} = useJournals()

const accountsById = computed(
  () => new Map(accounts.value.map((acc) => [acc.id, acc])),
)
const fundsById = computed(
  () => new Map(funds.value.map((fund) => [fund.id, fund])),
)

const dialogs = useJournalsDialogs({
  journals,
  postManual: (payload) => postManualMutation.mutateAsync(payload),
  reverseJournal: (args) => reverseMutation.mutateAsync(args),
})

const columns = computed(() =>
  createJournalColumns({
    canManage: canManageJournals.value,
    onView: dialogs.openDetail,
    onReverse: dialogs.openReverse,
  }),
)
</script>

<template>
  <PageCard title="Jurnal & Penyesuaian">
    <template #actions>
      <Button
        v-if="canManageJournals"
        type="button"
        class="shrink-0"
        data-testid="add-journal-button"
        @click="dialogs.openManual"
      >
        <Plus aria-hidden="true" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Daftar jurnal"
      message="Terjadi gangguan saat mengambil data jurnal akuntansi."
      :retry="() => void refetch()"
    />

    <JournalsTable
      v-else
      v-model:page="page"
      v-model:page-size="pageSize"
      v-model:sort="sort"
      v-model:source-type="sourceTypeFilter"
      v-model:status="statusFilter"
      v-model:fund-id="fundFilter"
      v-model:account-id="accountFilter"
      v-model:date-range="dateRange"
      :columns="columns"
      :data="journals"
      :is-loading="isPending"
      :total-items="totalItems"
      :funds="funds"
      :accounts="accounts"
      :active-filters-count="activeFiltersCount"
      @row-click="dialogs.openDetail"
      @open-filter="dialogs.filterOpen.value = true"
      @reset-filters="resetFilters"
    />

    <template #dialogs>
      <FilterDialog
        v-model:open="dialogs.filterOpen.value"
        title="Filter Jurnal"
        description="Saring daftar jurnal berdasarkan sumber, status, pos dana, akun COA, dan tanggal."
        @reset="resetFilters"
      >
        <JournalFilterFields
          v-model:source-type="sourceTypeFilter"
          v-model:status="statusFilter"
          v-model:fund-id="fundFilter"
          v-model:account-id="accountFilter"
          v-model:date-range="dateRange"
          :funds="funds"
          :accounts="accounts"
        />
      </FilterDialog>
      <ManualJournalDialog
        v-model:open="dialogs.manualOpen.value"
        :accounts="accounts"
        :cash-accounts="cashAccounts"
        :funds="funds"
        :submitting="postManualMutation.isPending.value"
        :error-message="dialogs.manualError.value"
        @submit="dialogs.handleManualSubmit"
      />
      <JournalDetailDialog
        v-model:open="dialogs.detailOpen.value"
        :entry="dialogs.detailEntry.value"
        :loading="dialogs.detailLoading.value"
        :accounts-by-id="accountsById"
        :funds-by-id="fundsById"
        :can-manage="canManageJournals"
        @reverse="dialogs.openReverse"
      />
      <ReverseJournalDialog
        :open="dialogs.reverseTarget.value !== null"
        :entry-number="dialogs.reverseTarget.value?.entryNumber"
        :submitting="reverseMutation.isPending.value"
        :error-message="dialogs.reverseError.value"
        @update:open="(val) => val || (dialogs.reverseTarget.value = null)"
        @submit="dialogs.handleReverse"
      />
    </template>
  </PageCard>
</template>
