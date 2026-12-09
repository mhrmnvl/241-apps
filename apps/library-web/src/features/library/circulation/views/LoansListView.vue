<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import LibraryFilterDialog from '@/shared/components/LibraryFilterDialog.vue'
import { extractLibraryError } from '@/shared/format'
import { createLoanColumns } from '../components/loanColumns'
import LoanFilterBar from '../components/LoanFilterBar.vue'
import MarkLostDialog from '../components/MarkLostDialog.vue'
import ReturnLoanDialog from '../components/ReturnLoanDialog.vue'
import { useLoans } from '../composables/useLoans'
import type { BookLoan, MarkLostInput, ReturnLoanInput } from '../types'

const { can } = useRoleGuard()
const canManage = computed(() => can('library-loans.manage'))
const {
  page,
  pageSize,
  search,
  status,
  borrowerType,
  overdueOnly,
  sort,
  loans,
  totalItems,
  isPending,
  isError,
  refetch,
  returnMutation,
  renewMutation,
  markLostMutation,
} = useLoans()

const filterOpen = ref(false)
const returnDialogOpen = ref(false)
const lostDialogOpen = ref(false)
const activeLoan = ref<BookLoan | null>(null)
const dialogError = ref<string | null>(null)

function resetFilters() {
  status.value = 'ACTIVE'
  borrowerType.value = 'ALL'
  overdueOnly.value = false
}

function openReturn(loan: BookLoan) {
  activeLoan.value = loan
  dialogError.value = null
  returnDialogOpen.value = true
}

function openMarkLost(loan: BookLoan) {
  activeLoan.value = loan
  dialogError.value = null
  lostDialogOpen.value = true
}

async function handleReturn(payload: { id: string; data: ReturnLoanInput }) {
  dialogError.value = null
  try {
    await returnMutation.mutateAsync(payload)
    returnDialogOpen.value = false
  } catch (error: unknown) {
    dialogError.value = extractLibraryError(
      error,
      'Gagal memproses pengembalian.',
    )
  }
}

async function handleMarkLost(payload: { id: string; data: MarkLostInput }) {
  dialogError.value = null
  try {
    await markLostMutation.mutateAsync(payload)
    lostDialogOpen.value = false
  } catch (error: unknown) {
    dialogError.value = extractLibraryError(
      error,
      'Gagal menandai buku hilang.',
    )
  }
}

const columns = computed(() =>
  createLoanColumns({
    canManage: canManage.value,
    onReturn: openReturn,
    onRenew: (loan) => renewMutation.mutate(loan.id),
    onMarkLost: openMarkLost,
  }),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Daftar Pinjaman</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat daftar pinjaman</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil data peminjaman.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="columns"
          :data="loans"
          :total-items="totalItems"
          :page="page"
          :page-size="pageSize"
          :sort="sort"
          :is-loading="isPending"
          item-label="pinjaman"
          @update:page="page = $event"
          @update:page-size="pageSize = $event"
          @update:sort="sort = $event"
        >
          <template #filters>
            <LoanFilterBar
              v-model:status="status"
              v-model:borrower-type="borrowerType"
              v-model:overdue-only="overdueOnly"
            />
          </template>

          <template #header-right>
            <SearchInput
              v-model="search"
              placeholder="Cari judul atau kode..."
              class="w-40"
            />
          </template>

          <template #mobile-filter>
            <Button
              type="button"
              variant="outline"
              class="shrink-0"
              @click="filterOpen = true"
            >
              <Filter aria-hidden="true" />
              Filter
            </Button>
          </template>

          <template #mobile-toolbar>
            <SearchInput
              v-model="search"
              placeholder="Cari judul atau kode..."
              class="w-full"
            />
          </template>

          <template #empty>
            <DataTableEmpty
              message="Belum ada data peminjaman yang sesuai filter."
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <LibraryFilterDialog
      v-model:open="filterOpen"
      title="Filter Pinjaman"
      description="Saring pinjaman berdasarkan status, tipe peminjam, dan keterlambatan."
      @reset="resetFilters"
    >
      <LoanFilterBar
        v-model:status="status"
        v-model:borrower-type="borrowerType"
        v-model:overdue-only="overdueOnly"
        full-width
      />
    </LibraryFilterDialog>

    <ReturnLoanDialog
      v-if="canManage"
      v-model:open="returnDialogOpen"
      :loan="activeLoan"
      :submitting="returnMutation.isPending.value"
      :error-message="dialogError"
      @submit="handleReturn"
    />
    <MarkLostDialog
      v-if="canManage"
      v-model:open="lostDialogOpen"
      :loan="activeLoan"
      :submitting="markLostMutation.isPending.value"
      :error-message="dialogError"
      @submit="handleMarkLost"
    />
  </div>
</template>
