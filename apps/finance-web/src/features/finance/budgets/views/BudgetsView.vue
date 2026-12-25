<script setup lang="ts">
import { FilterDialog, PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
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
  <PageCard title="Anggaran RAPBM">
    <template #actions>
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
    </template>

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

    <ServiceUnavailable
      v-else-if="isError"
      subject="Daftar RAPBM"
      message="Data rencana anggaran dan pagu gagal diambil."
      :retry="() => void refetch()"
    />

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

    <template #dialogs>
      <FilterDialog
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
      </FilterDialog>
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
    </template>
  </PageCard>
</template>
