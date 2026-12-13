<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ArrowDownCircle, ArrowUpCircle } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import FinanceFilterDialog from '../../shared/components/FinanceFilterDialog.vue'
import SavingsAccountSummaryCard from '../components/SavingsAccountSummaryCard.vue'
import SavingsDetailStatusAlerts from '../components/SavingsDetailStatusAlerts.vue'
import { createSavingsLedgerColumns } from '../components/savingsLedgerColumns'
import SavingsLedgerFilterFields from '../components/SavingsLedgerFilterFields.vue'
import SavingsLedgerTable from '../components/SavingsLedgerTable.vue'
import StudentSavingsDetailDialogs from '../components/StudentSavingsDetailDialogs.vue'
import { useSavingsDetailDialogs } from '../composables/useSavingsDetailDialogs'
import { useStudentSavingsDetail } from '../composables/useStudentSavingsDetail'

const route = useRoute()
const router = useRouter()
const userId = computed(() => String(route.params.userId ?? ''))

const {
  canRead,
  canTransact,
  canVoid,
  page,
  pageSize,
  sort,
  typeFilter,
  statusFilter,
  dateRange,
  activeFiltersCount,
  resetFilters,
  accountMeta,
  transactions,
  totalItems,
  isPending,
  isFetching,
  isError,
  refetch,
  cashAccounts,
  depositMutation,
  withdrawMutation,
  voidMutation,
} = useStudentSavingsDetail(userId)

const dialogs = useSavingsDetailDialogs({
  deposit: (payload) => depositMutation.mutateAsync(payload),
  withdraw: (payload) => withdrawMutation.mutateAsync(payload),
  voidTransaction: (payload) => voidMutation.mutateAsync(payload),
})

const cashAccountsById = computed(
  () => new Map(cashAccounts.value.map((item) => [item.id, item])),
)
const studentTitle = computed(
  () =>
    accountMeta.value?.studentName ||
    accountMeta.value?.studentNis ||
    'Detail Tabungan Santri',
)
const fixedStudentLabel = computed(() => {
  const name = accountMeta.value?.studentName
  const nis = accountMeta.value?.studentNis
  if (name && nis) return `${name} (${nis})`
  return name || nis || userId.value
})

useBreadcrumbs(() => {
  if (!accountMeta.value) return undefined
  return [
    { title: 'Tagihan & Tabungan', href: '#' },
    { title: 'Tabungan Santri', href: '/savings' },
    { title: studentTitle.value },
  ]
})

const columns = computed(() =>
  createSavingsLedgerColumns({
    cashAccountsById: cashAccountsById.value,
    canVoid: canVoid.value,
    onPrintSlip: dialogs.openSlip,
    onVoid: dialogs.openVoid,
  }),
)
</script>

<template>
  <div
    class="flex min-h-0 flex-1 flex-col"
    data-testid="savings-detail-view"
  >
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            label="Kembali ke tabungan"
            @click="void router.push('/savings')"
          />
          <CardTitle size="lg">{{ studentTitle }}</CardTitle>
        </div>

        <div
          v-if="canTransact && accountMeta"
          class="flex shrink-0 flex-wrap items-center gap-2"
        >
          <Button
            type="button"
            data-testid="detail-deposit-button"
            @click="dialogs.openDeposit"
          >
            <ArrowDownCircle aria-hidden="true" />
            Setor
          </Button>
          <Button
            type="button"
            variant="outline"
            data-testid="detail-withdraw-button"
            @click="dialogs.openWithdraw"
          >
            <ArrowUpCircle aria-hidden="true" />
            Tarik
          </Button>
        </div>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <SavingsDetailStatusAlerts
          :can-read="canRead"
          :is-pending="isPending"
          :is-error="isError"
          :has-account-meta="Boolean(accountMeta)"
          @back="void router.push('/savings')"
          @refetch="() => void refetch()"
        />

        <template v-if="canRead && !isPending && accountMeta">
          <SavingsAccountSummaryCard :account-meta="accountMeta" />

          <SavingsLedgerTable
            v-model:page="page"
            v-model:page-size="pageSize"
            v-model:sort="sort"
            v-model:type="typeFilter"
            v-model:status="statusFilter"
            v-model:date-range="dateRange"
            :columns="columns"
            :transactions="transactions"
            :is-fetching="isFetching"
            :total-items="totalItems"
            :active-filters-count="activeFiltersCount"
            @open-filter="dialogs.filterOpen.value = true"
            @reset-filters="resetFilters"
            @row-click="dialogs.openSlip"
          />
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>

    <StudentSavingsDetailDialogs
      v-if="canRead && !isPending && !(isError && !accountMeta) && accountMeta"
      v-model:slip-open="dialogs.slipOpen.value"
      v-model:deposit-open="dialogs.depositOpen.value"
      v-model:withdraw-open="dialogs.withdrawOpen.value"
      :account-meta="accountMeta"
      :user-id="userId"
      :fixed-student-label="fixedStudentLabel"
      :cash-accounts="cashAccounts"
      :cash-accounts-by-id="cashAccountsById"
      :can-read="canRead"
      :slip-target="dialogs.slipTarget.value"
      :deposit-submitting="depositMutation.isPending.value"
      :deposit-error="dialogs.depositError.value"
      :withdraw-submitting="withdrawMutation.isPending.value"
      :withdraw-error="dialogs.withdrawError.value"
      :void-target="dialogs.voidTarget.value"
      :void-submitting="voidMutation.isPending.value"
      :void-error="dialogs.voidError.value"
      @deposit="dialogs.handleDeposit"
      @withdraw="dialogs.handleWithdraw"
      @void-submit="dialogs.handleVoid"
      @close-void="dialogs.voidTarget.value = null"
    />

    <FinanceFilterDialog
      v-model:open="dialogs.filterOpen.value"
      title="Filter Mutasi Tabungan"
      description="Saring mutasi tabungan berdasarkan jenis, status, dan rentang tanggal."
      @reset="resetFilters"
    >
      <SavingsLedgerFilterFields
        v-model:type="typeFilter"
        v-model:status="statusFilter"
        v-model:date-range="dateRange"
      />
    </FinanceFilterDialog>
  </div>
</template>
