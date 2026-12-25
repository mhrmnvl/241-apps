<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { usePrintReport } from '../../shared/composables/usePrintReport'
import type { UpdateBudgetPlanPayload } from '../../shared/types'
import BudgetApproveDialog from '../components/BudgetApproveDialog.vue'
import BudgetDetailActions from '../components/BudgetDetailActions.vue'
import BudgetDirectionTable from '../components/BudgetDirectionTable.vue'
import BudgetPlanFormDialog from '../components/BudgetPlanFormDialog.vue'
import BudgetPrintSheet from '../components/BudgetPrintSheet.vue'
import BudgetSummaryCards from '../components/BudgetSummaryCards.vue'
import BudgetUnbudgetedTable from '../components/BudgetUnbudgetedTable.vue'
import { useBudgetDetail } from '../composables/useBudgetDetail'

const route = useRoute()
const router = useRouter()
const { printReport } = usePrintReport()

const budgetId = computed(() => String(route.params.id ?? ''))

const {
  canRead,
  canManage,
  canApprove,
  canExport,
  plan,
  realization,
  isPending,
  isError,
  refetch,
  academicYears,
  funds,
  categories,
  updateMutation,
  approveMutation,
  reviseMutation,
  exportMutation,
} = useBudgetDetail(() => budgetId.value)

useBreadcrumbs(() => {
  if (!plan.value) return undefined
  return [
    { title: 'Akuntansi & Laporan', href: '#' },
    { title: 'Anggaran RAPBM', href: '/budgets' },
    { title: plan.value.name },
  ]
})

const editOpen = ref(false)
const editError = ref<string | null>(null)
const approveOpen = ref(false)

const academicYearName = computed(() => {
  if (!plan.value) return '-'
  return (
    academicYears.value.find((year) => year.id === plan.value?.academicYearId)
      ?.name ?? plan.value.academicYearId
  )
})

const inflowLines = computed(() =>
  (realization.value?.lines ?? []).filter(
    (line) => line.direction === 'INFLOW',
  ),
)
const outflowLines = computed(() =>
  (realization.value?.lines ?? []).filter(
    (line) => line.direction === 'OUTFLOW',
  ),
)
const unbudgetedLines = computed(() => realization.value?.unbudgetedLines ?? [])

async function handleUpdate(id: string, payload: UpdateBudgetPlanPayload) {
  if (!id) return
  editError.value = null
  try {
    await updateMutation.mutateAsync(payload)
    editOpen.value = false
  } catch (error: unknown) {
    editError.value = readServiceError(
      error,
      'Gagal memperbarui rencana anggaran.',
    )
  }
}

async function handleConfirmApprove() {
  try {
    await approveMutation.mutateAsync()
    approveOpen.value = false
  } catch {
    return
  }
}

async function handleRevise() {
  try {
    const revised = await reviseMutation.mutateAsync()
    if (revised?.id) void router.push(`/budgets/${revised.id}`)
  } catch {
    return
  }
}
</script>

<template>
  <PageCard
    :title="plan?.name ?? 'Detail Anggaran RAPBM'"
    back-label="Kembali ke Anggaran RAPBM"
    @back="() => void router.push('/budgets')"
  >
    <template #actions>
      <BudgetDetailActions
        :plan="plan"
        :show-actions="Boolean(canRead && plan && realization && !isError)"
        :can-manage="canManage"
        :can-approve="canApprove"
        :can-export="canExport"
        :revising="reviseMutation.isPending.value"
        :exporting="exportMutation.isPending.value"
        @edit="editOpen = true"
        @approve="approveOpen = true"
        @revise="handleRevise"
        @print="printReport"
        @export-excel="() => exportMutation.mutate()"
      />
    </template>

    <div class="print-report space-y-4">
      <Alert
        v-if="!canRead"
        class="no-print"
        data-testid="budget-detail-no-read-alert"
      >
        <AlertTitle>Akses Detail RAPBM tidak tersedia</AlertTitle>
        <AlertDescription>
          Anda belum memiliki izin melihat rincian dan realisasi RAPBM
          (finance-budgets.read).
        </AlertDescription>
      </Alert>

      <ServiceUnavailable
        v-else-if="isError"
        class="no-print"
        subject="Realisasi RAPBM"
        message="Data detail atau realisasi rencana anggaran gagal diambil."
        :retry="() => void refetch()"
      />

      <p
        v-else-if="isPending"
        class="no-print py-8 text-center text-sm text-muted-foreground"
      >
        Memuat detail dan realisasi anggaran RAPBM...
      </p>

      <template v-else-if="plan && realization">
        <div class="no-print space-y-4">
          <BudgetSummaryCards
            :plan="plan"
            :realization="realization"
            :academic-year-name="academicYearName"
          />
          <BudgetDirectionTable
            direction="INFLOW"
            :lines="inflowLines"
          />
          <BudgetDirectionTable
            direction="OUTFLOW"
            :lines="outflowLines"
          />
          <BudgetUnbudgetedTable :lines="unbudgetedLines" />
        </div>

        <BudgetPrintSheet
          v-if="realization && !isError"
          :plan="plan"
          :realization="realization"
          :academic-year-name="academicYearName"
        />
      </template>
    </div>

    <template #dialogs>
      <BudgetPlanFormDialog
        v-model:open="editOpen"
        :editing="plan ?? null"
        :academic-years="academicYears"
        :funds="funds"
        :categories="categories"
        :submitting="updateMutation.isPending.value"
        :error-message="editError"
        @update="handleUpdate"
      />

      <BudgetApproveDialog
        :open="approveOpen"
        :plan-name="plan?.name"
        :submitting="approveMutation.isPending.value"
        @update:open="(val) => (approveOpen = val)"
        @confirm="handleConfirmApprove"
      />
    </template>
  </PageCard>
</template>
