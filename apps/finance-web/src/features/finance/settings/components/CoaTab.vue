<script setup lang="ts">
import { computed, ref } from 'vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import type { AccountItem } from '../../shared/types'
import { createCoaColumns } from './coaColumns'
import CoaFilterFields from './CoaFilterFields.vue'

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
</script>

<template>
  <div class="space-y-4">
    <Alert
      v-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat bagan akun</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Daftar akun COA gagal dimuat.</span>
        <Button
          type="button"
          variant="outline"
          @click="emit('retry')"
        >
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="filteredAccounts"
      :is-loading="isLoading"
      :page-size="25"
      item-label="akun COA"
    >
      <template #filters>
        <CoaFilterFields
          v-model:type-filter="typeFilter"
          v-model:normal-balance-filter="normalBalanceFilter"
          v-model:kind-filter="kindFilter"
          v-model:status-filter="statusFilter"
        />
      </template>

      <template #header-right>
        <SearchInput
          v-model="search"
          class="sm:w-44"
          label="Cari kode atau nama akun"
        />
      </template>

      <template #mobile-filter>
        <CoaFilterFields
          v-model:type-filter="typeFilter"
          v-model:normal-balance-filter="normalBalanceFilter"
          v-model:kind-filter="kindFilter"
          v-model:status-filter="statusFilter"
          compact
          type-test-id="coa-mobile-type-filter"
        />
      </template>

      <template #mobile-toolbar>
        <SearchInput
          v-model="search"
          class="w-full"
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
