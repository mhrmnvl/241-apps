<script setup lang="ts">
import { h, toRef } from 'vue'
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
import { createTransferConfirmationColumns } from '../../shared/transferConfirmationColumns'
import type {
  CashAccountItem,
  TransferConfirmationItem,
} from '../../shared/types'
import { useTransferConfirmations } from '../composables/useTransferConfirmations'
import ApproveTransferDialog from './ApproveTransferDialog.vue'
import RejectTransferDialog from './RejectTransferDialog.vue'
import TransferConfirmationRowActions from './TransferConfirmationRowActions.vue'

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

const columns = createTransferConfirmationColumns({
  withPayer: true,
  actions: (item) =>
    h(TransferConfirmationRowActions, {
      item,
      canCreate: props.canCreate,
      onDownloadProof: (row: TransferConfirmationItem) =>
        void handleDownloadProof(row),
      onApprove: openApprove,
      onReject: openReject,
      onPrintReceipt: (paymentId: string) => emit('print-receipt', paymentId),
    }),
})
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

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="items"
      :is-loading="listQuery.isPending.value"
      :total-items="meta?.total ?? 0"
      :page="page"
      :page-size="meta?.limit"
      hide-per-page
      item-label="konfirmasi"
      @update:page="page = $event"
    >
      <template #empty>
        Tidak ada konfirmasi transfer pada filter saat ini.
      </template>
    </DataTable>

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
