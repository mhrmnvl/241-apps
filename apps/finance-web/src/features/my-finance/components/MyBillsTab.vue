<script setup lang="ts">
import { Filter, RefreshCw } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  StudentBillItem,
  TableColumn,
} from '@/features/finance/shared/types'
import type { MySortState } from '../composables/useMyFinance'
import MyBillFilterFields from './MyBillFilterFields.vue'

defineProps<{
  columns: TableColumn<StudentBillItem>[]
  bills: StudentBillItem[]
  totalItems: number
  isLoading: boolean
  isError: boolean
  activeFiltersCount: number
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<MySortState>('sort', { required: true })
const statusFilter = defineModel<'ALL' | StudentBillItem['status']>(
  'statusFilter',
  { required: true },
)
const scheduleFilter = defineModel<'ALL' | 'OVERDUE'>('scheduleFilter', {
  required: true,
})

const emit = defineEmits<{
  refetch: []
  resetFilters: []
  openFilter: []
  rowClick: [row: StudentBillItem]
}>()
</script>

<template>
  <Alert
    v-if="isError"
    variant="destructive"
    role="alert"
  >
    <AlertTitle>Gagal memuat daftar tagihan</AlertTitle>
    <AlertDescription class="flex flex-wrap items-center justify-between gap-2">
      <span>Terjadi gangguan saat mengambil daftar tagihan Anda.</span>
      <Button
        type="button"
        variant="outline"
        @click="emit('refetch')"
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
    :data="bills"
    :is-loading="isLoading"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :sort="sort"
    item-label="tagihan"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @update:sort="sort = $event"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <MyBillFilterFields
        v-model:status="statusFilter"
        v-model:schedule="scheduleFilter"
        inline
      />
    </template>

    <template #mobile-filter>
      <Button
        type="button"
        variant="outline"
        class="relative shrink-0"
        data-testid="my-bills-mobile-filter"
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
            ? 'Tidak ada tagihan yang cocok dengan filter saat ini.'
            : 'Belum ada tagihan atau cicilan yang tercatat.'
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
