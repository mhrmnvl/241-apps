<script setup lang="ts">
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  AcademicYearRefItem,
  BudgetPlanItem,
  BudgetPlanStatus,
  TableColumn,
} from '../../shared/types'
import BudgetFilterFields from './BudgetFilterFields.vue'

defineProps<{
  columns: TableColumn<BudgetPlanItem>[]
  data: BudgetPlanItem[]
  isLoading: boolean
  academicYears: AcademicYearRefItem[]
  activeFiltersCount: number
}>()

const academicYearId = defineModel<string>('academicYearId', { required: true })
const status = defineModel<'ALL' | BudgetPlanStatus>('status', {
  required: true,
})
const search = defineModel<string>('search', { required: true })

const emit = defineEmits<{
  rowClick: [plan: BudgetPlanItem]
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
    item-label="rencana anggaran"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <BudgetFilterFields
        v-model:academic-year-id="academicYearId"
        v-model:status="status"
        :academic-years="academicYears"
        inline
      />
    </template>

    <template #header-right>
      <SearchInput
        v-model="search"
        label="Cari nama rencana atau tahun ajaran"
        class="sm:w-56"
      />
    </template>

    <template #mobile-filter>
      <Button
        type="button"
        variant="outline"
        class="relative shrink-0"
        data-testid="budgets-mobile-filter"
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
        label="Cari nama rencana atau tahun ajaran"
        class="w-full"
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
            ? 'Tidak ada rencana anggaran yang cocok dengan filter saat ini.'
            : 'Belum ada rencana anggaran RAPBM.'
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
