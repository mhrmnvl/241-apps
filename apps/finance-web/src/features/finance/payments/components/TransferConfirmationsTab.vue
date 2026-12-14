<script setup lang="ts">
import { toRef } from 'vue'
import { RefreshCw } from '@lucide/vue'
import { SearchInput } from '@mts241alikhlash/ui'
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
import type { CashAccountItem } from '../../shared/types'
import { useTransferConfirmations } from '../composables/useTransferConfirmations'
import ApproveTransferDialog from './ApproveTransferDialog.vue'
import RejectTransferDialog from './RejectTransferDialog.vue'
import TransferConfirmationsTable from './TransferConfirmationsTable.vue'

const props = defineProps<{
  canRead: boolean
  canCreate: boolean
  cashAccounts: readonly CashAccountItem[]
}>()

const emit = defineEmits<{
  'print-receipt': [paymentId: string]
}>()

const {
  page,
  statusFilter,
  search,
  listQuery,
  items,
  meta,
  totalPages,
  approveTarget,
  approveError,
  approveMutation,
  rejectTarget,
  rejectionReason,
  rejectError,
  rejectMutation,
  openApprove,
  openReject,
  handleApprove,
  handleReject,
  handleDownloadProof,
} = useTransferConfirmations(toRef(props, 'canRead'))
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex flex-wrap items-center gap-2">
        <div class="w-44">
          <Select v-model="statusFilter">
            <SelectTrigger data-testid="transfer-status-filter">
              <SelectValue placeholder="Status" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="PENDING">Menunggu</SelectItem>
              <SelectItem value="APPROVED">Diterima</SelectItem>
              <SelectItem value="REJECTED">Ditolak</SelectItem>
              <SelectItem value="ALL">Semua Status</SelectItem>
            </SelectContent>
          </Select>
        </div>
      </div>

      <SearchInput
        v-model="search"
        class="w-full sm:w-64"
        label="Cari no. konfirmasi, nama, atau NIS"
      />
    </div>

    <Alert
      v-if="listQuery.isError.value"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat antrean konfirmasi transfer</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Terjadi gangguan saat mengambil data konfirmasi transfer.</span>
        <Button
          type="button"
          variant="outline"
          @click="() => void listQuery.refetch()"
        >
          <RefreshCw aria-hidden="true" />
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <div
      v-else-if="listQuery.isPending.value && items.length === 0"
      class="space-y-2"
    >
      <Skeleton class="h-12 w-full" />
      <Skeleton class="h-12 w-full" />
    </div>

    <div
      v-else-if="items.length === 0"
      class="rounded-md border p-8 text-center text-control text-muted-foreground"
    >
      Tidak ada konfirmasi transfer pada filter saat ini.
    </div>

    <TransferConfirmationsTable
      v-else
      :items="items"
      :can-create="canCreate"
      @download-proof="(item) => void handleDownloadProof(item)"
      @approve="openApprove"
      @reject="openReject"
      @print-receipt="emit('print-receipt', $event)"
    />

    <div
      v-if="meta && totalPages > 1"
      class="flex items-center justify-between gap-2 text-control text-muted-foreground"
    >
      <span>Halaman {{ meta.page }} dari {{ totalPages }}</span>
      <div class="flex items-center gap-2">
        <Button
          type="button"
          variant="outline"
          size="sm"
          :disabled="page <= 1"
          @click="page -= 1"
        >
          Sebelumnya
        </Button>
        <Button
          type="button"
          variant="outline"
          size="sm"
          :disabled="page >= totalPages"
          @click="page += 1"
        >
          Berikutnya
        </Button>
      </div>
    </div>

    <ApproveTransferDialog
      :open="approveTarget !== null"
      :confirmation="approveTarget"
      :cash-accounts="cashAccounts"
      :submitting="approveMutation.isPending.value"
      :error-message="approveError"
      @update:open="(val) => val || (approveTarget = null)"
      @submit="handleApprove"
    />

    <RejectTransferDialog
      v-model:rejection-reason="rejectionReason"
      :target="rejectTarget"
      :error-message="rejectError"
      :submitting="rejectMutation.isPending.value"
      @close="rejectTarget = null"
      @confirm="handleReject"
    />
  </div>
</template>
