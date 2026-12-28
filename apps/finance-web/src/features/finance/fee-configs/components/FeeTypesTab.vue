<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  activeFilter,
  DataTable,
  DataTableEmpty,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { isOperationalFund } from '../../shared/format'
import type { AccountItem, FeeTypeItem, FundItem } from '../../shared/types'
import { createFeeTypeColumns } from './feeTypeColumns'
import FeeTypesFilterFields from './FeeTypesFilterFields.vue'
import { BILLING_CYCLE_LABELS } from '../../shared/config'

const props = defineProps<{
  feeTypes: FeeTypeItem[]
  funds: FundItem[]
  accounts: AccountItem[]
  isLoading: boolean
  isError: boolean
  canManage: boolean
}>()

const emit = defineEmits<{
  edit: [row: FeeTypeItem]
  toggleStatus: [row: FeeTypeItem]
  retry: []
}>()

const fundFilter = ref('ALL')
const cycleFilter = ref<'ALL' | FeeTypeItem['billingCycle']>('ALL')
const statusFilter = ref<'ALL' | 'ACTIVE' | 'INACTIVE'>('ALL')
const search = ref('')

const operationalFunds = computed(() => props.funds.filter(isOperationalFund))
const fundsById = computed(
  () => new Map(props.funds.map((item) => [item.id, item])),
)
const accountsById = computed(
  () => new Map(props.accounts.map((item) => [item.id, item])),
)

const filteredFeeTypes = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  return props.feeTypes.filter((row) => {
    if (fundFilter.value !== 'ALL' && row.fundId !== fundFilter.value) {
      return false
    }
    if (cycleFilter.value !== 'ALL' && row.billingCycle !== cycleFilter.value) {
      return false
    }
    if (statusFilter.value === 'ACTIVE' && !row.isActive) return false
    if (statusFilter.value === 'INACTIVE' && row.isActive) return false
    if (!keyword) return true
    return (
      row.code.toLocaleLowerCase('id').includes(keyword) ||
      row.name.toLocaleLowerCase('id').includes(keyword)
    )
  })
})

function resetFilters() {
  fundFilter.value = 'ALL'
  cycleFilter.value = 'ALL'
  statusFilter.value = 'ALL'
  search.value = ''
}

const columns = computed(() =>
  createFeeTypeColumns({
    fundsById: fundsById.value,
    accountsById: accountsById.value,
    canManage: props.canManage,
    onEdit: (row) => emit('edit', row),
    onToggleStatus: (row) => emit('toggleStatus', row),
  }),
)

const activeFilters = computed(() => [
  ...activeFilter('Pos Dana', fundFilter, props.funds),
  ...activeFilter('Siklus', cycleFilter, BILLING_CYCLE_LABELS),
  ...activeFilter('Status', statusFilter, {
    ACTIVE: 'Aktif',
    INACTIVE: 'Nonaktif',
  }),
])
</script>

<template>
  <div class="space-y-4">
    <ServiceUnavailable
      v-if="isError"
      subject="Jenis biaya"
      message="Terjadi gangguan saat mengambil daftar jenis biaya."
      :retry="() => emit('retry')"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="filteredFeeTypes"
      :is-loading="isLoading"
      item-label="jenis biaya"
      :active-filters="activeFilters"
    >
      <template #filters>
        <FeeTypesFilterFields
          v-model:fund-filter="fundFilter"
          v-model:cycle-filter="cycleFilter"
          v-model:status-filter="statusFilter"
          :operational-funds="operationalFunds"
        />
      </template>

      <template #search>
        <SearchInput
          v-model="search"
          label="Cari kode atau nama biaya"
        />
      </template>

      <template #empty>
        <DataTableEmpty
          :message="
            activeFilters.length || search
              ? 'Tidak ada jenis biaya yang sesuai dengan filter.'
              : 'Belum ada jenis biaya yang terdaftar.'
          "
        >
          <Button
            v-if="activeFilters.length || search"
            type="button"
            variant="outline"
            @click="resetFilters"
          >
            Atur Ulang Filter
          </Button>
        </DataTableEmpty>
      </template>
    </DataTable>
  </div>
</template>
