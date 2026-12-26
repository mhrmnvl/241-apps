<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { useAuthSession, useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  ConfirmDialog,
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useInventoryMetadata } from '../../reference-data/composables/useInventoryMetadata'
import { createLoanColumns } from '../components/loanColumns'
import ReturnLoanDialog from '../components/ReturnLoanDialog.vue'
import { useLoans } from '../composables/useLoans'
import type { InventoryLoan, ReturnLoanInput } from '../types'

const router = useRouter()
const { can } = useRoleGuard()
const { user } = useAuthSession()
const { metadata } = useInventoryMetadata()
const {
  page,
  pageSize,
  search,
  loans,
  totalItems,
  isPending,
  isFetching,
  loadError,
  refetch,
  cancelMutation,
  returnMutation,
} = useLoans()

const isReturnOpen = ref(false)
const selectedLoan = ref<InventoryLoan | null>(null)

function openReturnDialog(loan: InventoryLoan) {
  selectedLoan.value = loan
  isReturnOpen.value = true
}

const loanToCancel = ref<InventoryLoan | null>(null)

function canCancel(loan: InventoryLoan) {
  return (
    can('inventory-loans.create') &&
    loan.requesterId === user.value?.id &&
    loan.status?.systemKey === 'LOAN_PENDING'
  )
}

function handleCancel() {
  if (!loanToCancel.value) return
  cancelMutation.mutate(loanToCancel.value.id, {
    onSettled: () => {
      loanToCancel.value = null
    },
  })
}

async function handleReturnSubmit(payload: {
  loanId: string
  data: ReturnLoanInput
}) {
  try {
    await returnMutation.mutateAsync({
      id: payload.loanId,
      data: payload.data,
    })
    isReturnOpen.value = false
  } catch {
    return
  }
}

const columns = computed(() =>
  createLoanColumns({
    rowOffset: (page.value - 1) * pageSize.value,
    statuses: metadata.value.statuses,
    canUpdate: can('inventory-loans.update'),
    canCancel,
    onReturn: openReturnDialog,
    onCancel: (loan) => {
      loanToCancel.value = loan
    },
  }),
)
</script>

<template>
  <PageCard title="Transaksi Peminjaman">
    <template
      v-if="can('inventory-loans.create')"
      #actions
    >
      <Button @click="void router.push('/loans/create')">
        <Plus class="size-4" /> Pinjam Aset
      </Button>
    </template>
    <ServiceUnavailable
      v-if="loadError"
      subject="Transaksi peminjaman"
      :message="loadError"
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />
    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="loans"
      :total-items="totalItems"
      :page="page"
      :page-size="pageSize"
      :is-loading="isPending"
      item-label="peminjaman"
      @update:page="page = $event"
      @update:page-size="pageSize = $event"
    >
      <template #header-right>
        <SearchInput
          v-model="search"
          label="Cari nomor pinjam atau tujuan"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada peminjaman yang sesuai." />
      </template>
    </DataTable>
    <template #dialogs>
      <ConfirmDialog
        :open="loanToCancel !== null"
        title="Batalkan Peminjaman?"
        :description="`Pengajuan ${loanToCancel?.loanNumber ?? ''} dibatalkan dan unitnya bisa dipinjam lagi. Ini tidak bisa diurungkan.`"
        confirm-label="Batalkan Peminjaman"
        cancel-label="Kembali"
        :busy="cancelMutation.isPending.value"
        destructive
        @update:open="loanToCancel = null"
        @confirm="handleCancel"
      />
      <ReturnLoanDialog
        v-if="can('inventory-loans.update')"
        v-model:open="isReturnOpen"
        :loan="selectedLoan"
        :is-submitting="returnMutation.isPending.value"
        @submit="void handleReturnSubmit($event)"
      />
    </template>
  </PageCard>
</template>
