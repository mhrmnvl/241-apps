<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  activeFilter,
  DataTable,
  DataTableEmpty,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import type { AccountItem } from '../../shared/types'
import { createCoaColumns } from './coaColumns'
import CoaFilterFields from './CoaFilterFields.vue'
import { ACCOUNT_TYPE_LABELS, NORMAL_BALANCE_LABELS } from '../../shared/config'

const props = defineProps<{
  accounts: AccountItem[]
  isLoading: boolean
  isError: boolean
  deleteAccount: (account: AccountItem) => Promise<void>
}>()

const emit = defineEmits<{
  edit: [account: AccountItem]
  toggleStatus: [account: AccountItem]
  retry: []
}>()

const typeFilter = ref<'ALL' | AccountItem['type']>('ALL')
const normalBalanceFilter = ref<'ALL' | AccountItem['normalBalance']>('ALL')
const kindFilter = ref<'ALL' | 'POSTING' | 'HEADER'>('ALL')
const statusFilter = ref<'ALL' | 'ACTIVE' | 'INACTIVE'>('ALL')
const search = ref('')

const filteredAccounts = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  return props.accounts.filter((acc) => {
    if (typeFilter.value !== 'ALL' && acc.type !== typeFilter.value) {
      return false
    }
    if (
      normalBalanceFilter.value !== 'ALL' &&
      acc.normalBalance !== normalBalanceFilter.value
    ) {
      return false
    }
    if (kindFilter.value === 'POSTING' && !acc.isPosting) return false
    if (kindFilter.value === 'HEADER' && acc.isPosting) return false
    if (statusFilter.value === 'ACTIVE' && !acc.isActive) return false
    if (statusFilter.value === 'INACTIVE' && acc.isActive) return false
    if (!keyword) return true
    return (
      acc.code.toLocaleLowerCase('id').includes(keyword) ||
      acc.name.toLocaleLowerCase('id').includes(keyword)
    )
  })
})

const columns = computed(() =>
  createCoaColumns({
    onEdit: (acc) => emit('edit', acc),
    onToggleStatus: (acc) => emit('toggleStatus', acc),
    onDelete: (acc) => props.deleteAccount(acc),
  }),
)

const activeFilters = computed(() => [
  ...activeFilter('Tipe', typeFilter, ACCOUNT_TYPE_LABELS),
  ...activeFilter('Saldo Normal', normalBalanceFilter, NORMAL_BALANCE_LABELS),
  ...activeFilter('Jenis', kindFilter, {
    POSTING: 'Posting',
    HEADER: 'Header',
  }),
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
      subject="Bagan akun"
      message="Daftar akun COA gagal dimuat."
      :retry="() => emit('retry')"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="filteredAccounts"
      :is-loading="isLoading"
      item-label="akun COA"
      :active-filters="activeFilters"
    >
      <template #filters>
        <CoaFilterFields
          v-model:type-filter="typeFilter"
          v-model:normal-balance-filter="normalBalanceFilter"
          v-model:kind-filter="kindFilter"
          v-model:status-filter="statusFilter"
        />
      </template>

      <template #search>
        <SearchInput
          v-model="search"
          label="Cari kode atau nama akun"
        />
      </template>

      <template #empty>
        <DataTableEmpty
          message="Tidak ada akun COA yang sesuai dengan pencarian."
        />
      </template>
    </DataTable>
  </div>
</template>
