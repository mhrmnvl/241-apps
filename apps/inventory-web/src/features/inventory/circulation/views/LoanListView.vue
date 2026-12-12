<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { clampPageLimit } from '@/shared/format'
import { useInventoryMetadata } from '../../reference-data/composables/useInventoryMetadata'
import { createLoanColumns } from '../components/loanColumns'
import ReturnLoanDialog from '../components/ReturnLoanDialog.vue'
import { useLoans } from '../composables/useLoans'
import type { InventoryLoan, ReturnLoanInput } from '../types'

const router = useRouter()
const { can } = useRoleGuard()
const { metadata } = useInventoryMetadata()
const {
  page,
  pageSize,
  keyword,
  loans,
  totalItems,
  isPending,
  loadError,
  refetch,
  returnMutation,
} = useLoans()

const isReturnOpen = ref(false)
const selectedLoan = ref<InventoryLoan | null>(null)

function openReturnDialog(loan: InventoryLoan) {
  selectedLoan.value = loan
  isReturnOpen.value = true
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
    rowOffset: (page.value - 1) * clampPageLimit(pageSize.value),
    statuses: metadata.value.statuses,
    canUpdate: can('inventory-loans.update'),
    onReturn: openReturnDialog,
  }),
)
</script>

<template>
  <div class="space-y-6 px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Transaksi Peminjaman</CardTitle>
        <Button
          v-if="can('inventory-loans.create')"
          size="sm"
          @click="void router.push('/loans/create')"
        >
          <Plus class="size-4" />
          Pinjam Aset
        </Button>
      </CardHeader>

      <CardContent variant="standard">
        <div class="space-y-4">
          <div class="flex items-center justify-between gap-4">
            <SearchInput
              :model-value="keyword"
              label="Cari nomor pinjam atau tujuan"
              @update:model-value="keyword = $event ?? ''"
            />
          </div>

          <Alert
            v-if="loadError"
            variant="destructive"
          >
            <AlertTitle>Gagal Memuat Transaksi Peminjaman</AlertTitle>
            <AlertDescription class="flex items-center justify-between gap-4">
              <span>{{ loadError }}</span>
              <Button
                type="button"
                variant="outline"
                size="sm"
                @click="void refetch()"
              >
                Coba Lagi
              </Button>
            </AlertDescription>
          </Alert>

          <DataTable
            :columns="columns"
            :data="loans"
            :total-items="totalItems"
            :page="page"
            :page-size="clampPageLimit(pageSize)"
            :is-loading="isPending"
            item-label="peminjaman"
            @update:page="page = $event"
            @update:page-size="pageSize = clampPageLimit($event)"
          />
        </div>
      </CardContent>
    </Card>

    <ReturnLoanDialog
      v-if="can('inventory-loans.update')"
      v-model:open="isReturnOpen"
      :loan="selectedLoan"
      :is-submitting="returnMutation.isPending.value"
      @submit="void handleReturnSubmit($event)"
    />
  </div>
</template>
