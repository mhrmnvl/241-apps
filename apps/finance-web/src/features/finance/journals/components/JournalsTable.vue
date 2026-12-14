<script setup lang="ts">
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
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

defineProps<{
  columns: TableColumn<JournalEntryItem>[]
  data: JournalEntryItem[]
  isLoading: boolean
  totalItems: number
  funds: FundItem[]
  accounts: AccountItem[]
  activeFiltersCount: number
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
  openFilter: []
  resetFilters: []
}>()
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
        inline
      />
    </template>

    <template #mobile-filter>
      <Button
        type="button"
        variant="outline"
        class="relative shrink-0"
        data-testid="journals-mobile-filter"
        @click="emit('openFilter')"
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

    <template #mobile-chips>
      <div
        v-if="activeFiltersCount"
        class="flex flex-wrap gap-2"
      >
        <Button
          type="button"
          variant="outline"
          @click="emit('resetFilters')"
        >
          Atur Ulang Filter ({{ activeFiltersCount }})
        </Button>
      </div>
    </template>

    <template #empty>
      <DataTableEmpty
        :message="
          activeFiltersCount
            ? 'Tidak ada jurnal yang cocok dengan filter.'
            : 'Belum ada jurnal akuntansi tercatat.'
        "
      >
        <Button
          v-if="activeFiltersCount"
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
