<script setup lang="ts">
import { computed } from 'vue'
import { Plus } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { FundItem } from '../../shared/types'
import CategoryFormDialog from '../components/CategoryFormDialog.vue'
import { createFundColumns } from '../components/fundColumns'
import FundCategoriesPanel from '../components/FundCategoriesPanel.vue'
import FundFormDialog from '../components/FundFormDialog.vue'
import { useFundsDialogs } from '../composables/useFundsDialogs'
import { useFundsSettings } from '../composables/useFundsSettings'

const {
  funds,
  fundsPending,
  fundsError,
  refetchFunds,
  accounts,
  selectedFundId,
  selectedFund,
  categories,
  categoriesPending,
  categoriesError,
  refetchCategories,
  createFundMutation,
  updateFundMutation,
  setFundStatusMutation,
  removeFundMutation,
  createCategoryMutation,
  updateCategoryMutation,
  setCategoryStatusMutation,
} = useFundsSettings()

const {
  fundDialogOpen,
  editingFund,
  fundFormError,
  categoryDialogOpen,
  editingCategory,
  categoryFormError,
  openCreateFund,
  openEditFund,
  handleCreateFund,
  handleUpdateFund,
  openCreateCategory,
  openEditCategory,
  handleCreateCategory,
  handleUpdateCategory,
} = useFundsDialogs({
  selectedFundId,
  createFund: (payload) => createFundMutation.mutateAsync(payload),
  updateFund: (args) => updateFundMutation.mutateAsync(args),
  createCategory: (args) => createCategoryMutation.mutateAsync(args),
  updateCategory: (args) => updateCategoryMutation.mutateAsync(args),
})

const isFundExpanded = (fund: FundItem) => selectedFundId.value === fund.id

function toggleFund(fund: FundItem) {
  selectedFundId.value = selectedFundId.value === fund.id ? null : fund.id
}

const columns = computed(() =>
  createFundColumns({
    isExpanded: isFundExpanded,
    onToggleExpand: toggleFund,
    onAddCategory: openCreateCategory,
    onEdit: openEditFund,
    onToggleStatus: (fund) => {
      void setFundStatusMutation.mutateAsync({
        id: fund.id,
        isActive: !fund.isActive,
      })
    },
    onDelete: (fund) => removeFundMutation.mutateAsync(fund.id),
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
        <CardTitle size="lg">Pos &amp; Kategori</CardTitle>
        <Button
          v-if="!fundsError"
          type="button"
          class="shrink-0"
          data-testid="add-fund-button"
          @click="openCreateFund"
        >
          <Plus aria-hidden="true" />
          Tambah
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="fundsError"
          variant="destructive"
          role="alert"
          class="shrink-0"
        >
          <AlertTitle>Gagal memuat daftar pos</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil data pos dana.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetchFunds()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="columns"
          :data="funds"
          :is-loading="fundsPending"
          :row-clickable="() => true"
          :row-expanded="isFundExpanded"
          hide-pagination
          hide-per-page
          item-label="pos dana"
          @row-click="toggleFund"
        >
          <template #expanded>
            <FundCategoriesPanel
              :categories="categories"
              :accounts="accounts"
              :is-loading="categoriesPending"
              :is-error="categoriesError"
              @edit="openEditCategory"
              @toggle-status="
                (cat) =>
                  void setCategoryStatusMutation.mutateAsync({
                    fundId: cat.fundId,
                    categoryId: cat.id,
                    isActive: !cat.isActive,
                  })
              "
              @retry="() => void refetchCategories()"
            />
          </template>
          <template #empty>
            <DataTableEmpty
              message="Belum ada pos dana yang terdaftar. Tambahkan pos operasional untuk mulai mengelola kategori transaksi."
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <FundFormDialog
      v-model:open="fundDialogOpen"
      :editing="editingFund"
      :submitting="
        createFundMutation.isPending.value || updateFundMutation.isPending.value
      "
      :error-message="fundFormError"
      @create="handleCreateFund"
      @update="handleUpdateFund"
    />

    <CategoryFormDialog
      v-if="selectedFund"
      v-model:open="categoryDialogOpen"
      :fund-id="selectedFund.id"
      :accounts="accounts"
      :editing="editingCategory"
      :submitting="
        createCategoryMutation.isPending.value ||
        updateCategoryMutation.isPending.value
      "
      :error-message="categoryFormError"
      @create="handleCreateCategory"
      @update="handleUpdateCategory"
    />
  </div>
</template>
