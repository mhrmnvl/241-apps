<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent, CardFooter } from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { usePrintReport } from '../../shared/composables/usePrintReport'
import type { UpdateBudgetPlanPayload } from '../../shared/types'
import BudgetApproveDialog from '../components/BudgetApproveDialog.vue'
import BudgetDetailHeader from '../components/BudgetDetailHeader.vue'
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <BudgetDetailHeader
        :plan="plan"
        :show-actions="Boolean(canRead && plan && realization && !isError)"
        :can-manage="canManage"
        :can-approve="canApprove"
        :can-export="canExport"
        :revising="reviseMutation.isPending.value"
        :exporting="exportMutation.isPending.value"
        @back="() => void router.push('/budgets')"
        @edit="editOpen = true"
        @approve="approveOpen = true"
        @revise="handleRevise"
        @print="printReport"
        @export-excel="() => exportMutation.mutate()"
      />

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <div class="print-report shrink-0 space-y-4">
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

          <Alert
            v-else-if="isError"
            class="no-print"
            variant="destructive"
            role="alert"
          >
            <AlertTitle>Gagal memuat realisasi RAPBM</AlertTitle>
            <AlertDescription class="flex items-center justify-between gap-2">
              <span>
                Data detail atau realisasi rencana anggaran gagal diambil.
              </span>
              <Button
                type="button"
                variant="outline"
                @click="() => void refetch()"
              >
                Coba Lagi
              </Button>
            </AlertDescription>
          </Alert>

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
      </CardContent>
      <CardFooter
        plain
        class="no-print"
      />
    </Card>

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
  </div>
</template>
