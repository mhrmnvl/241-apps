<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ArrowDownCircle, ArrowUpCircle } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type {
  DepositSavingsPayload,
  StudentSavingsAccountItem,
  WithdrawSavingsPayload,
} from '../../shared/types'
import { createSavingsAccountColumns } from '../components/savingsAccountColumns'
import SavingsAccountsTable from '../components/SavingsAccountsTable.vue'
import SavingsDialogs from '../components/SavingsDialogs.vue'
import SavingsLiabilityCard from '../components/SavingsLiabilityCard.vue'
import { useSavings } from '../composables/useSavings'

const router = useRouter()

const {
  canRead,
  canTransact,
  page,
  pageSize,
  sort,
  activeStatusFilter,
  search,
  activeFiltersCount,
  resetFilters,
  accounts,
  totalItems,
  totalSavingsLiability,
  isPending,
  isError,
  refetch,
  cashAccounts,
  students,
  depositMutation,
  withdrawMutation,
} = useSavings()

const accountsByUserId = computed(
  () => new Map(accounts.value.map((account) => [account.userId, account])),
)

const filterOpen = ref(false)
const depositOpen = ref(false)
const depositError = ref<string | null>(null)
const withdrawOpen = ref(false)
const withdrawError = ref<string | null>(null)

function openDeposit() {
  depositError.value = null
  depositOpen.value = true
}

function openWithdraw() {
  withdrawError.value = null
  withdrawOpen.value = true
}

function openDetail(row: StudentSavingsAccountItem) {
  void router.push(`/savings/${row.userId}`)
}

async function handleDeposit(payload: DepositSavingsPayload) {
  depositError.value = null
  try {
    await depositMutation.mutateAsync(payload)
    depositOpen.value = false
  } catch (error: unknown) {
    depositError.value = readServiceError(
      error,
      'Gagal mencatat setoran tabungan.',
    )
  }
}

async function handleWithdraw(payload: WithdrawSavingsPayload) {
  withdrawError.value = null
  try {
    await withdrawMutation.mutateAsync(payload)
    withdrawOpen.value = false
  } catch (error: unknown) {
    withdrawError.value = readServiceError(
      error,
      'Gagal mencatat penarikan tabungan.',
    )
  }
}

const columns = computed(() =>
  createSavingsAccountColumns({ onView: openDetail }),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Tabungan Santri</CardTitle>
        <div
          v-if="canTransact"
          class="flex shrink-0 flex-wrap items-center gap-2"
        >
          <Button
            type="button"
            data-testid="savings-deposit-button"
            @click="openDeposit"
          >
            <ArrowDownCircle aria-hidden="true" />
            Setor
          </Button>
          <Button
            type="button"
            variant="outline"
            data-testid="savings-withdraw-button"
            @click="openWithdraw"
          >
            <ArrowUpCircle aria-hidden="true" />
            Tarik
          </Button>
        </div>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="!canRead"
          class="shrink-0"
          data-testid="savings-no-read-alert"
        >
          <AlertTitle>Akses daftar tabungan tidak tersedia</AlertTitle>
          <AlertDescription>
            Anda belum memiliki izin membaca daftar rekening tabungan santri
            (finance-savings.read).
          </AlertDescription>
        </Alert>

        <Alert
          v-else-if="isError"
          variant="destructive"
          role="alert"
          class="shrink-0"
        >
          <AlertTitle>Gagal memuat data tabungan santri</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>
              Terjadi gangguan saat mengambil daftar rekening tabungan santri.
            </span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <template v-else>
          <SavingsLiabilityCard
            :is-pending="isPending"
            :total-savings-liability="totalSavingsLiability"
          />

          <SavingsAccountsTable
            v-model:page="page"
            v-model:page-size="pageSize"
            v-model:sort="sort"
            v-model:active-status="activeStatusFilter"
            v-model:search="search"
            :columns="columns"
            :accounts="accounts"
            :is-pending="isPending"
            :total-items="totalItems"
            :active-filters-count="activeFiltersCount"
            @open-filter="filterOpen = true"
            @reset-filters="resetFilters"
            @row-click="openDetail"
          />
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>

    <SavingsDialogs
      v-model:filter-open="filterOpen"
      v-model:active-status="activeStatusFilter"
      v-model:deposit-open="depositOpen"
      v-model:withdraw-open="withdrawOpen"
      :students="students"
      :accounts-by-user-id="accountsByUserId"
      :cash-accounts="cashAccounts"
      :can-read="canRead"
      :deposit-submitting="depositMutation.isPending.value"
      :deposit-error="depositError"
      :withdraw-submitting="withdrawMutation.isPending.value"
      :withdraw-error="withdrawError"
      @reset-filters="resetFilters"
      @deposit="handleDeposit"
      @withdraw="handleWithdraw"
    />
  </div>
</template>
