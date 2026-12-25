<script setup lang="ts">
import { h } from 'vue'
import {
  DataTable,
  DataTableEmpty,
  SearchInput,
  SelectFilter,
  ServiceUnavailable,
  filterOptions,
} from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import type { PaginationMeta } from '@mts241alikhlash/web-shared/types/api'
import { CASHIER_DEPOSIT_STATUS_LABELS } from '../../shared/config'
import type {
  CashierDepositItem,
  CashierDepositStatus,
} from '../../shared/types'
import { createDepositColumns } from './depositColumns'

const props = defineProps<{
  deposits: CashierDepositItem[]
  depositsMeta: PaginationMeta | null
  loading: boolean
  error: boolean
  actionError: string | null
  canCreate: boolean
  canApprove: boolean
  submitPending: boolean
  receivePending: boolean
}>()

const emit = defineEmits<{
  refetch: []
  print: [deposit: CashierDepositItem]
  edit: [deposit: CashierDepositItem]
  submit: [deposit: CashierDepositItem]
  receive: [deposit: CashierDepositItem]
  reject: [deposit: CashierDepositItem]
}>()

const page = defineModel<number>('page', { required: true })
const statusFilter = defineModel<'ALL' | CashierDepositStatus>('statusFilter', {
  required: true,
})
const search = defineModel<string>('search', { required: true })

const statusOptions = filterOptions(
  'Semua Status',
  CASHIER_DEPOSIT_STATUS_LABELS,
)
const columns = createDepositColumns((deposit) =>
  createDepositColumns({
    canCreate: props.canCreate,
    canApprove: props.canApprove,
    submitPending: props.submitPending,
    receivePending: props.receivePending,
    onPrint: (deposit) => emit('print', deposit),
    onEdit: (deposit) => emit('edit', deposit),
    onSubmit: (deposit) => emit('submit', deposit),
    onReceive: (deposit) => emit('receive', deposit),
    onReject: (deposit) => emit('reject', deposit),
  }),
)
</script>

<template>
  <div class="space-y-4">
    <Alert
      v-if="actionError"
      variant="destructive"
      role="alert"
    >
      <AlertDescription>{{ actionError }}</AlertDescription>
    </Alert>
    <ServiceUnavailable
      v-if="error"
      subject="Daftar setoran"
      message="Terjadi gangguan saat mengambil daftar setoran."
      :retry="() => emit('refetch')"
    />
    <DataTable
      v-else
      mobile="cards"
      hide-per-page
      :columns="columns"
      :data="deposits"
      :is-loading="loading"
      :total-items="depositsMeta?.total ?? 0"
      :page="page"
      :page-size="depositsMeta?.limit ?? 20"
      item-label="setoran"
      @update:page="page = $event"
    >
      <template #filters>
        <SelectFilter
          v-model="statusFilter"
          label="Status"
          :options="statusOptions"
        />
      </template>
      <template #header-right>
        <SearchInput
          v-model="search"
          label="Cari no. setoran atau catatan"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada setoran kasir yang tercatat." />
      </template>
    </DataTable>
  </div>
</template>
