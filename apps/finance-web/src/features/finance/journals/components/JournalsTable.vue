<script setup lang="ts">
import { computed } from 'vue'
import {
  activeDateRange,
  activeFilter,
  DataTable,
  DataTableEmpty,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  AccountItem,
  DateRangeValue,
  FundItem,
  JournalEntryItem,
  TableColumn,
} from '../../shared/types'
import type { JournalSortState } from '../composables/useJournals'
import JournalFilterFields from './JournalFilterFields.vue'
import {
  JOURNAL_SOURCE_TYPE_LABELS,
  JOURNAL_STATUS_LABELS,
} from '../../shared/config'

const props = defineProps<{
  columns: TableColumn<JournalEntryItem>[]
  data: JournalEntryItem[]
  isLoading: boolean
  totalItems: number
  funds: FundItem[]
  accounts: AccountItem[]
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<JournalSortState>('sort', { required: true })
const sourceType = defineModel<'ALL' | JournalEntryItem['sourceType']>(
  'sourceType',
  { required: true },
)
const status = defineModel<'ALL' | JournalEntryItem['status']>('status', {
  required: true,
})
const fundId = defineModel<string>('fundId', { required: true })
const accountId = defineModel<string>('accountId', { required: true })
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })

const emit = defineEmits<{
  rowClick: [entry: JournalEntryItem]
  resetFilters: []
}>()

const activeFilters = computed(() => [
  ...activeFilter('Sumber', sourceType, JOURNAL_SOURCE_TYPE_LABELS),
  ...activeFilter('Status', status, JOURNAL_STATUS_LABELS),
  ...activeFilter('Pos Dana', fundId, props.funds),
  ...activeFilter('Akun COA', accountId, props.accounts),
  ...activeDateRange('Tanggal', dateRange),
])
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="data"
    :is-loading="isLoading"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :sort="sort"
    item-label="jurnal"
    :active-filters="activeFilters"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @update:sort="sort = $event"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <JournalFilterFields
        v-model:source-type="sourceType"
        v-model:status="status"
        v-model:fund-id="fundId"
        v-model:account-id="accountId"
        v-model:date-range="dateRange"
        :funds="funds"
        :accounts="accounts"
      />
    </template>

    <template #empty>
      <DataTableEmpty
        :message="
          activeFilters.length
            ? 'Tidak ada jurnal yang cocok dengan filter.'
            : 'Belum ada jurnal akuntansi tercatat.'
        "
      >
        <Button
          v-if="activeFilters.length"
          type="button"
          variant="outline"
          @click="emit('resetFilters')"
        >
          Atur Ulang Filter
        </Button>
      </DataTableEmpty>
    </template>
  </DataTable>
</template>
