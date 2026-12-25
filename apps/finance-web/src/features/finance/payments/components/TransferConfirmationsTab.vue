<script setup lang="ts">
import { computed, toRef } from 'vue'
import {
  DataTable,
  DataTableEmpty,
  SearchInput,
  SelectFilter,
  ServiceUnavailable,
  filterOptions,
} from '@mts241alikhlash/ui'
import { TRANSFER_CONFIRMATION_STATUS_LABELS } from '../../shared/config'
import type {
  CashAccountItem,
  TransferConfirmationItem,
} from '../../shared/types'
import { useTransferConfirmations } from '../composables/useTransferConfirmations'
import ApproveTransferDialog from './ApproveTransferDialog.vue'
import RejectTransferDialog from './RejectTransferDialog.vue'
import { createTransferConfirmationColumns } from './transferConfirmationColumns'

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

const statusOptions = filterOptions(
  'Semua Status',
  TRANSFER_CONFIRMATION_STATUS_LABELS,
)
const columns = computed(() =>
  createTransferConfirmationColumns({
    canCreate: props.canCreate,
    onDownloadProof: (item) => void handleDownloadProof(item),
    onApprove: openApprove,
    onReject: openReject,
    onPrintReceipt: (paymentId) => emit('print-receipt', paymentId),
  }),
)
</script>

<template>
  <div class="space-y-4">
    <ServiceUnavailable
      v-if="listQuery.isError.value"
      subject="Antrean konfirmasi transfer"
      message="Terjadi gangguan saat mengambil data konfirmasi transfer."
      :retry="() => void listQuery.refetch()"
      :is-retrying="listQuery.isFetching.value"
    />
    <DataTable
      v-else
      mobile="cards"
      hide-per-page
      :columns="columns"
      :data="items"
      :is-loading="listQuery.isPending.value"
      :total-items="meta?.total ?? 0"
      :page="page"
      :page-size="meta?.limit ?? 20"
      item-label="konfirmasi transfer"
      @update:page="page = $event"
    >
      <template #filters>
        <SelectFilter
          v-model="statusFilter"
          label="Status"
          :options="statusOptions"
          data-testid="transfer-status-filter"
        />
      </template>
      <template #header-right>
        <SearchInput
          v-model="search"
          label="Cari no. konfirmasi, nama, atau NIS"
        />
      </template>
      <template #empty>
        <DataTableEmpty
          message="Tidak ada konfirmasi transfer pada filter saat ini."
        />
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
