<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { formatMonthYear } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import {
  extractUnconfiguredEmployees,
  notifyEmployeeError,
} from '@/shared/api/errorMessage'
import PayrollRunTotals from '../components/PayrollRunTotals.vue'
import RecalculateComparison from '../components/RecalculateComparison.vue'
import { createRunPayslipColumns } from '../components/runPayslipColumns'
import RunWorkflowActions from '../components/RunWorkflowActions.vue'
import {
  usePayrollRunDetail,
  usePayrollRunMutations,
  usePayrollRunPayslips,
} from '../composables/usePayrollRuns'
import {
  RUN_KIND_LABEL,
  RUN_STATUS_LABEL,
  type PreviousDraftComparison,
} from '../types'

const route = useRoute()
const router = useRouter()
const runId = computed(() => String(route.params.id ?? ''))

const detailQuery = usePayrollRunDetail(runId)
const payslipsQuery = usePayrollRunPayslips(runId)
const { recalculateMutation, submitMutation, approveMutation } =
  usePayrollRunMutations()

const previousDraft = ref<PreviousDraftComparison | null>(null)
const currentRun = computed(() => detailQuery.data.value ?? null)
const payslips = computed(() => payslipsQuery.data.value ?? [])
const isWorking = computed(
  () =>
    recalculateMutation.isPending.value ||
    submitMutation.isPending.value ||
    approveMutation.isPending.value,
)

const loadError = computed(() => {
  const error = detailQuery.error.value ?? payslipsQuery.error.value
  return error
    ? readServiceError(error, 'Gagal memuat perhitungan gaji.')
    : null
})

const payslipColumns = createRunPayslipColumns(
  (payslip) =>
    void router.push({ name: 'PayslipDetail', params: { id: payslip.id } }),
)

function reload() {
  void detailQuery.refetch()
  void payslipsQuery.refetch()
}

async function handleRecalculate() {
  try {
    const recalculated = await recalculateMutation.mutateAsync(runId.value)
    previousDraft.value = recalculated.previousDraft
    toast.success('Perhitungan gaji berhasil diperbarui.')
  } catch (error: unknown) {
    const missing = extractUnconfiguredEmployees(error)
    if (missing && missing.length > 0) {
      toast.error(
        `Belum punya komponen gaji: ${missing.join(', ')}. Tetapkan dulu, jangan dibayar nol.`,
      )
      return
    }
    notifyEmployeeError(error, 'Gagal menghitung ulang penggajian.')
  }
}

async function handleSubmit() {
  try {
    await submitMutation.mutateAsync(runId.value)
    toast.success('Perhitungan gaji diajukan untuk persetujuan.')
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal mengajukan penggajian.')
  }
}

async function handleApprove() {
  try {
    await approveMutation.mutateAsync(runId.value)
    toast.success('Perhitungan gaji disetujui dan dikunci.')
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menyetujui penggajian.')
  }
}

useBreadcrumbs(() => {
  const name = currentRun.value
    ? formatMonthYear(currentRun.value.year, currentRun.value.month)
    : null
  if (!name) return null
  const trail = route.meta.breadcrumbs ?? []
  return [...trail.slice(0, -1), { title: name }]
})
</script>

<template>
  <PageCard
    :title="
      currentRun
        ? formatMonthYear(currentRun.year, currentRun.month)
        : 'Perhitungan Gaji'
    "
    :subtitle="
      currentRun
        ? `Dibuat oleh ${currentRun.createdBy.displayName ?? '-'} · pembulatan ${currentRun.roundingRule}`
        : undefined
    "
    back-label="Kembali ke daftar perhitungan"
    @back="void router.push('/salary/runs')"
  >
    <template
      v-if="currentRun"
      #badge
    >
      <Badge
        :variant="currentRun.status === 'APPROVED' ? 'default' : 'secondary'"
      >
        {{ RUN_STATUS_LABEL[currentRun.status] }}
      </Badge>
      <Badge variant="outline">{{ RUN_KIND_LABEL[currentRun.kind] }}</Badge>
    </template>

    <template
      v-if="currentRun"
      #actions
    >
      <RunWorkflowActions
        :run="currentRun"
        :is-working="isWorking"
        @recalculate="void handleRecalculate()"
        @submit="void handleSubmit()"
        @approve="void handleApprove()"
      />
    </template>

    <ServiceUnavailable
      v-if="loadError"
      subject="Perhitungan gaji"
      :message="loadError"
      :retry="reload"
      :is-retrying="
        detailQuery.isFetching.value || payslipsQuery.isFetching.value
      "
    />

    <p
      v-else-if="!currentRun"
      class="py-12 text-center text-sm text-muted-foreground"
    >
      Memuat…
    </p>

    <template v-else>
      <PayrollRunTotals :totals="currentRun.totals" />

      <RecalculateComparison
        v-if="previousDraft"
        :comparison="previousDraft"
      />

      <DataTable
        mobile="cards"
        :columns="payslipColumns"
        :data="payslips"
        :is-loading="payslipsQuery.isPending.value"
        item-label="slip gaji"
        hide-pagination
        hide-per-page
      >
        <template #empty>
          <DataTableEmpty message="Tidak ada slip gaji pada perhitungan ini." />
        </template>
      </DataTable>
    </template>
  </PageCard>
</template>
