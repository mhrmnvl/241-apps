<script setup lang="ts">
import {
  DataTable,
  DataTableEmpty,
  SelectFilter,
  ServiceUnavailable,
  filterOptions,
} from '@mts241alikhlash/ui'
import { TRANSFER_CONFIRMATION_STATUS_LABELS } from '@/features/finance/shared/config'
import type {
  MeBankAccountItem,
  TransferConfirmationItem,
  TransferConfirmationStatus,
} from '@/features/finance/shared/types'
import MyTransferBankAccountsCard from './MyTransferBankAccountsCard.vue'
import { createMyTransferConfirmationColumns } from './myTransferConfirmationColumns'

defineProps<{
  bankAccounts: readonly MeBankAccountItem[]
  transferConfirmations: TransferConfirmationItem[]
  totalItems: number
  pageSize: number
  isLoading: boolean
  isError: boolean
}>()

const page = defineModel<number>('page', { required: true })
const statusFilter = defineModel<'ALL' | TransferConfirmationStatus>(
  'statusFilter',
  { required: true },
)

const emit = defineEmits<{
  openDialog: []
  copyAccountNumber: [accountNumber: string]
  refetch: []
  downloadProof: [item: TransferConfirmationItem]
}>()

const statusOptions = filterOptions(
  'Semua Status',
  TRANSFER_CONFIRMATION_STATUS_LABELS,
)
const columns = createMyTransferConfirmationColumns({
  onDownloadProof: (item) => emit('downloadProof', item),
})
</script>

<template>
  <div class="space-y-4">
    <MyTransferBankAccountsCard
      :bank-accounts="bankAccounts"
      @open-dialog="emit('openDialog')"
      @copy-account-number="emit('copyAccountNumber', $event)"
    />

    <h3 class="text-control font-semibold text-foreground">
      Riwayat Konfirmasi Transfer
    </h3>

    <ServiceUnavailable
      v-if="isError"
      subject="Riwayat konfirmasi transfer"
      message="Terjadi gangguan saat mengambil data konfirmasi transfer."
      :retry="() => emit('refetch')"
    />

    <DataTable
      v-else
      mobile="cards"
      hide-per-page
      :columns="columns"
      :data="transferConfirmations"
      :is-loading="isLoading"
      :total-items="totalItems"
      :page="page"
      :page-size="pageSize"
      item-label="konfirmasi transfer"
      @update:page="page = $event"
    >
      <template #filters>
        <SelectFilter
          v-model="statusFilter"
          label="Status"
          :options="statusOptions"
        />
      </template>

      <template #empty>
        <DataTableEmpty message="Belum ada konfirmasi transfer yang dikirim." />
      </template>
    </DataTable>
  </div>
</template>
