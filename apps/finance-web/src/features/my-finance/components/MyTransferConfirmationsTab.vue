<script setup lang="ts">
import { h } from 'vue'
import { Download, RefreshCw } from '@lucide/vue'
import { DataTable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { createTransferConfirmationColumns } from '@/features/finance/shared/transferConfirmationColumns'
import type {
  MeBankAccountItem,
  TransferConfirmationItem,
  TransferConfirmationStatus,
} from '@/features/finance/shared/types'
import MyTransferBankAccountsCard from './MyTransferBankAccountsCard.vue'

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

const columns = createTransferConfirmationColumns({
  withPayer: false,
  actions: (item) =>
    h(
      Button,
      {
        type: 'button',
        variant: 'outline',
        size: 'sm',
        'data-testid': `my-transfer-proof-button-${item.id}`,
        onClick: () => emit('downloadProof', item),
      },
      () => [h(Download, { 'aria-hidden': true }), 'Unduh Bukti'],
    ),
})
</script>

<template>
  <div class="space-y-4">
    <MyTransferBankAccountsCard
      :bank-accounts="bankAccounts"
      @open-dialog="emit('openDialog')"
      @copy-account-number="emit('copyAccountNumber', $event)"
    />

    <div class="flex flex-wrap items-center justify-between gap-2">
      <h3 class="text-control font-semibold text-foreground">
        Riwayat Konfirmasi Transfer
      </h3>
      <div class="w-44">
        <Select v-model="statusFilter">
          <SelectTrigger>
            <SelectValue placeholder="Semua Status" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="ALL">Semua Status</SelectItem>
            <SelectItem value="PENDING">Menunggu</SelectItem>
            <SelectItem value="APPROVED">Diterima</SelectItem>
            <SelectItem value="REJECTED">Ditolak</SelectItem>
          </SelectContent>
        </Select>
      </div>
    </div>

    <Alert
      v-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat riwayat konfirmasi transfer</AlertTitle>
      <AlertDescription
        class="flex flex-wrap items-center justify-between gap-2"
      >
        <span>Terjadi gangguan saat mengambil data konfirmasi transfer.</span>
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
      :data="transferConfirmations"
      :is-loading="isLoading && transferConfirmations.length === 0"
      :total-items="totalItems"
      :page="page"
      :page-size="pageSize"
      hide-per-page
      item-label="konfirmasi"
      @update:page="page = $event"
    >
      <template #empty>Belum ada konfirmasi transfer yang dikirim.</template>
    </DataTable>
  </div>
</template>
