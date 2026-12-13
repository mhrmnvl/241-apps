<script setup lang="ts">
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type { StudentSavingsAccountItem, TableColumn } from '../../shared/types'
import type { SavingsAccountSortState } from '../composables/useSavings'
import SavingsAccountFilterFields from './SavingsAccountFilterFields.vue'

defineProps<{
  columns: TableColumn<StudentSavingsAccountItem>[]
  accounts: StudentSavingsAccountItem[]
  isPending: boolean
  totalItems: number
  activeFiltersCount: number
}>()

const emit = defineEmits<{
  openFilter: []
  resetFilters: []
  rowClick: [row: StudentSavingsAccountItem]
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<SavingsAccountSortState>('sort', { required: true })
const activeStatus = defineModel<'ALL' | 'ACTIVE' | 'INACTIVE'>(
  'activeStatus',
  { required: true },
)
const search = defineModel<string>('search', { required: true })
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="accounts"
    :is-loading="isPending"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :sort="sort"
    item-label="rekening tabungan"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @update:sort="sort = $event"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <SavingsAccountFilterFields
        v-model:active-status="activeStatus"
        inline
      />
    </template>

    <template #header-right>
      <SearchInput
        v-model="search"
        class="sm:w-44"
        label="Cari nama atau NIS santri"
      />
    </template>

    <template #mobile-filter>
      <Button
        type="button"
        variant="outline"
        class="relative shrink-0"
        data-testid="savings-mobile-filter"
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

    <template #mobile-toolbar>
      <SearchInput
        v-model="search"
        class="w-full"
        label="Cari nama atau NIS santri"
      />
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
          activeFiltersCount || search
            ? 'Tidak ada rekening tabungan yang cocok dengan filter saat ini.'
            : 'Belum ada rekening tabungan santri. Gunakan tombol Setor untuk mencatat setoran pertama.'
        "
      >
        <Button
          v-if="activeFiltersCount || search"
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
