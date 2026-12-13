<script setup lang="ts">
import { RefreshCw } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type {
  MeBankAccountItem,
  TransferConfirmationItem,
  TransferConfirmationStatus,
} from '@/features/finance/shared/types'
import MyTransferBankAccountsCard from './MyTransferBankAccountsCard.vue'
import MyTransferConfirmationsTable from './MyTransferConfirmationsTable.vue'

defineProps<{
  bankAccounts: readonly MeBankAccountItem[]
  transferConfirmations: TransferConfirmationItem[]
  totalPages: number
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

    <div
      v-else-if="isLoading && transferConfirmations.length === 0"
      class="space-y-2"
    >
      <Skeleton class="h-12 w-full" />
      <Skeleton class="h-12 w-full" />
    </div>

    <div
      v-else-if="transferConfirmations.length === 0"
      class="rounded-md border p-6 text-center text-control text-muted-foreground"
    >
      Belum ada konfirmasi transfer yang dikirim.
    </div>

    <MyTransferConfirmationsTable
      v-else
      v-model:page="page"
      :transfer-confirmations="transferConfirmations"
      :total-pages="totalPages"
      @download-proof="emit('downloadProof', $event)"
    />
  </div>
</template>
