<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import FinanceFilterDialog from '../../shared/components/FinanceFilterDialog.vue'
import type { BudgetPlanItem } from '../../shared/types'
import BudgetApproveDialog from '../components/BudgetApproveDialog.vue'
import BudgetFilterFields from '../components/BudgetFilterFields.vue'
import BudgetPlanFormDialog from '../components/BudgetPlanFormDialog.vue'
import BudgetsTable from '../components/BudgetsTable.vue'
import { createBudgetColumns } from '../components/budgetColumns'
import { useBudgets } from '../composables/useBudgets'
import { useBudgetsDialogs } from '../composables/useBudgetsDialogs'

const router = useRouter()

const {
  canRead,
  canManage,
  canApprove,
  academicYearFilter,
  statusFilter,
  search,
  activeFiltersCount,
  resetFilters,
  plans,
  isPending,
  isError,
  refetch,
  academicYears,
  funds,
  categories,
  createMutation,
  updateMutation,
  approveMutation,
  reviseMutation,
} = useBudgets()

const academicYearsById = computed(
  () => new Map(academicYears.value.map((item) => [item.id, item.name])),
)

const filteredPlans = computed(() => {
  const term = search.value.trim().toLowerCase()
  if (!term) return plans.value
  return plans.value.filter((plan) => {
    const yearName =
      academicYearsById.value.get(plan.academicYearId)?.toLowerCase() ?? ''
    return plan.name.toLowerCase().includes(term) || yearName.includes(term)
  })
})

function openDetail(plan: BudgetPlanItem) {
  void router.push(`/budgets/${plan.id}`)
}

const dialogs = useBudgetsDialogs({
  createPlan: (payload) => createMutation.mutateAsync(payload),
  updatePlan: (args) => updateMutation.mutateAsync(args),
  approvePlan: (id) => approveMutation.mutateAsync(id),
  revisePlan: (id) => reviseMutation.mutateAsync(id),
  navigateToDetail: (id) => {
    void router.push(`/budgets/${id}`)
  },
})

const columns = computed(() =>
  createBudgetColumns({
    academicYearsById: academicYearsById.value,
    canManage: canManage.value,
    canApprove: canApprove.value,
    onView: openDetail,
    onEdit: dialogs.openEdit,
    onApprove: dialogs.openApprove,
    onRevise: (plan) => {
      void dialogs.handleRevise(plan)
    },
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
        <CardTitle size="lg">Anggaran RAPBM</CardTitle>
        <Button
          v-if="canManage"
          type="button"
          class="shrink-0"
          data-testid="add-budget-button"
          @click="dialogs.openCreate"
        >
          <Plus aria-hidden="true" />
          Buat Draf RAPBM
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="!canRead"
          class="shrink-0"
          data-testid="budgets-no-read-alert"
        >
          <AlertTitle>Akses Anggaran RAPBM tidak tersedia</AlertTitle>
          <AlertDescription>
            Anda belum memiliki izin melihat daftar rencana anggaran RAPBM
            (finance-budgets.read).
          </AlertDescription>
        </Alert>

        <Alert
          v-else-if="isError"
          variant="destructive"
          role="alert"
          class="shrink-0"
        >
          <AlertTitle>Gagal memuat daftar RAPBM</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Data rencana anggaran dan pagu gagal diambil.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Coba Lagi
            </Button>
          </AlertDescription>
        </Alert>

        <BudgetsTable
          v-else
          v-model:academic-year-id="academicYearFilter"
          v-model:status="statusFilter"
          v-model:search="search"
          :columns="columns"
          :data="filteredPlans"
          :is-loading="isPending"
          :academic-years="academicYears"
          :active-filters-count="activeFiltersCount"
          @row-click="openDetail"
          @open-filter="dialogs.filterOpen.value = true"
          @reset-filters="resetFilters"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <FinanceFilterDialog
      v-model:open="dialogs.filterOpen.value"
      title="Filter Anggaran RAPBM"
      description="Saring daftar rencana anggaran berdasarkan tahun ajaran dan status persetujuan."
      @reset="resetFilters"
    >
      <BudgetFilterFields
        v-model:academic-year-id="academicYearFilter"
        v-model:status="statusFilter"
        :academic-years="academicYears"
      />
    </FinanceFilterDialog>

    <BudgetPlanFormDialog
      v-model:open="dialogs.formOpen.value"
      :editing="dialogs.editingPlan.value"
      :academic-years="academicYears"
      :funds="funds"
      :categories="categories"
      :submitting="
        createMutation.isPending.value || updateMutation.isPending.value
      "
      :error-message="dialogs.formError.value"
      @create="dialogs.handleCreate"
      @update="dialogs.handleUpdate"
    />

    <BudgetApproveDialog
      :open="dialogs.approveTarget.value !== null"
      :plan-name="dialogs.approveTarget.value?.name"
      :submitting="approveMutation.isPending.value"
      @update:open="(val) => val || (dialogs.approveTarget.value = null)"
      @confirm="dialogs.handleConfirmApprove"
    />
  </div>
</template>
