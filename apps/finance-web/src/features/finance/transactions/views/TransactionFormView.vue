<script setup lang="ts">
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import OverBudgetConfirmDialog from '../components/OverBudgetConfirmDialog.vue'
import TransactionForm from '../components/TransactionForm.vue'
import { useTransactionFormPage } from '../composables/useTransactionFormPage'

const {
  canSubmit,
  canApprove,
  isEdit,
  transactionQuery,
  editingTx,
  cashAccounts,
  funds,
  isEditable,
  showForm,
  formError,
  overBudgetRequired,
  overBudgetCreateState,
  overBudgetFundName,
  overBudgetCategoryName,
  createMutation,
  isSubmitting,
  goBack,
  handleCreate,
  handleConfirmOverBudgetCreate,
  handleUpdate,
} = useTransactionFormPage()
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-2">
          <BackButton
            label="Kembali ke kas harian"
            @click="goBack"
          />
          <CardTitle size="lg">
            {{ isEdit ? 'Ubah Transaksi Kas' : 'Tambah Transaksi Kas' }}
          </CardTitle>
        </div>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <div
          v-if="isEdit && transactionQuery.isPending.value"
          class="space-y-3 shrink-0"
          data-testid="transaction-form-loading"
        >
          <Skeleton class="h-10 w-1/2" />
          <Skeleton class="h-28 w-full" />
        </div>

        <Alert
          v-else-if="isEdit && (transactionQuery.isError.value || !editingTx)"
          variant="destructive"
          role="alert"
          class="shrink-0"
        >
          <AlertTitle>Transaksi tidak ditemukan</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>
              Terjadi gangguan saat memuat transaksi kas atau data tidak
              tersedia.
            </span>
            <Button
              type="button"
              variant="outline"
              @click="() => void transactionQuery.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <Alert
          v-else-if="isEdit && !isEditable"
          variant="destructive"
          role="alert"
          class="shrink-0"
          data-testid="transaction-not-editable-alert"
        >
          <AlertTitle>Transaksi tidak dapat diubah</AlertTitle>
          <AlertDescription>
            Hanya transaksi dengan status Draf atau Ditolak yang dapat diubah.
          </AlertDescription>
        </Alert>

        <div
          v-else
          class="w-full max-w-3xl shrink-0"
          data-testid="transaction-form-page"
        >
          <TransactionForm
            :key="editingTx?.id ?? 'new'"
            :editing="editingTx"
            :cash-accounts="cashAccounts"
            :funds="funds"
            :can-submit="canSubmit"
            :can-approve="canApprove"
            :submitting="isSubmitting"
            :error-message="formError"
            :over-budget-required="overBudgetRequired"
            @create="handleCreate"
            @update="handleUpdate"
          />
        </div>
      </CardContent>

      <CardFooter
        v-if="showForm"
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="isSubmitting"
          @click="goBack"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="transaction-form"
          :disabled="isSubmitting"
          data-testid="submit-transaction-form"
        >
          {{ isSubmitting ? 'Menyimpan...' : 'Simpan' }}
        </Button>
      </CardFooter>
      <CardFooter
        v-else
        plain
      />
    </Card>

    <OverBudgetConfirmDialog
      :open="overBudgetCreateState !== null"
      :fund-name="overBudgetFundName"
      :category-name="overBudgetCategoryName"
      :details="overBudgetCreateState?.details ?? null"
      :submitting="createMutation.isPending.value"
      @update:open="(val) => val || (overBudgetCreateState = null)"
      @confirm="() => void handleConfirmOverBudgetCreate()"
    />
  </div>
</template>
