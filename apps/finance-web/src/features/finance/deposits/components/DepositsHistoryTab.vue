<script setup lang="ts">
import { h } from 'vue'
import { RefreshCw } from '@lucide/vue'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { PaginationMeta } from '@mts241alikhlash/web-shared/types/api'
import type {
  CashierDepositItem,
  CashierDepositStatus,
} from '../../shared/types'
import { createDepositColumns } from './depositColumns'
import DepositRowActions from './DepositRowActions.vue'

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

const columns = createDepositColumns((deposit) =>
  h(DepositRowActions, {
    deposit,
    canCreate: props.canCreate,
    canApprove: props.canApprove,
    submitPending: props.submitPending,
    receivePending: props.receivePending,
    onPrint: (item: CashierDepositItem) => emit('print', item),
    onEdit: (item: CashierDepositItem) => emit('edit', item),
    onSubmit: (item: CashierDepositItem) => emit('submit', item),
    onReceive: (item: CashierDepositItem) => emit('receive', item),
    onReject: (item: CashierDepositItem) => emit('reject', item),
  }),
)
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="w-44">
        <Select v-model="statusFilter">
          <SelectTrigger>
            <SelectValue placeholder="Semua Status" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="ALL">Semua Status</SelectItem>
            <SelectItem value="DRAFT">Draf</SelectItem>
            <SelectItem value="SUBMITTED">Diajukan</SelectItem>
            <SelectItem value="RECEIVED">Diterima</SelectItem>
            <SelectItem value="REJECTED">Ditolak</SelectItem>
          </SelectContent>
        </Select>
      </div>

      <SearchInput
        v-model="search"
        class="w-full sm:w-64"
        label="Cari no. setoran atau catatan"
      />
    </div>

    <Alert
      v-if="actionError"
      variant="destructive"
      role="alert"
    >
      <AlertDescription>{{ actionError }}</AlertDescription>
    </Alert>

    <Alert
      v-if="error"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat daftar setoran</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Terjadi gangguan saat mengambil daftar setoran.</span>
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
      :data="deposits"
      :is-loading="loading && deposits.length === 0"
      :total-items="depositsMeta?.total ?? 0"
      :page="page"
      :page-size="depositsMeta?.limit"
      hide-per-page
      item-label="setoran"
      @update:page="page = $event"
    >
      <template #empty>Belum ada setoran kasir yang tercatat.</template>
    </DataTable>
  </div>
</template>
