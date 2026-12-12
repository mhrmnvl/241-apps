<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { BackButton } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import {
  extractUnconfiguredEmployees,
  notifyHrError,
} from '@/shared/api/errorMessage'
import { formatPeriod, formatRupiah } from '@/shared/money'
import RecalculateComparison from '../components/RecalculateComparison.vue'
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

function openPayslip(id: string) {
  void router.push({ name: 'PayslipDetail', params: { id } })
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
    notifyHrError(error, 'Gagal menghitung ulang penggajian.')
  }
}

async function handleSubmit() {
  try {
    await submitMutation.mutateAsync(runId.value)
    toast.success('Perhitungan gaji diajukan untuk persetujuan.')
  } catch (error: unknown) {
    notifyHrError(error, 'Gagal mengajukan penggajian.')
  }
}

async function handleApprove() {
  try {
    await approveMutation.mutateAsync(runId.value)
    toast.success('Perhitungan gaji disetujui dan dikunci.')
  } catch (error: unknown) {
    notifyHrError(error, 'Gagal menyetujui penggajian.')
  }
}

useBreadcrumbs(() => {
  const name = currentRun.value
    ? formatPeriod(currentRun.value.year, currentRun.value.month)
    : null
  if (!name) return null
  const trail = route.meta.breadcrumbs ?? []
  return [...trail.slice(0, -1), { title: name }]
})
</script>

<template>
  <div class="space-y-6 p-4 sm:p-6">
    <div
      v-if="detailQuery.isPending.value && !currentRun"
      class="py-12 text-center text-sm text-muted-foreground"
    >
      Memuat…
    </div>

    <template v-else-if="currentRun">
      <div class="flex flex-wrap items-start justify-between gap-4">
        <div>
          <div class="flex items-center gap-2">
            <BackButton
              label="Kembali ke daftar perhitungan"
              @click="void router.push('/payroll/runs')"
            />
            <h1 class="text-lg font-semibold">
              {{ formatPeriod(currentRun.year, currentRun.month) }}
            </h1>
            <Badge
              :variant="
                currentRun.status === 'APPROVED' ? 'default' : 'secondary'
              "
            >
              {{ RUN_STATUS_LABEL[currentRun.status] }}
            </Badge>
            <Badge variant="outline">
              {{ RUN_KIND_LABEL[currentRun.kind] }}
            </Badge>
          </div>
          <p class="text-sm text-muted-foreground">
            Dibuat oleh {{ currentRun.createdBy.displayName ?? '-' }} ·
            pembulatan {{ currentRun.roundingRule }}
          </p>
        </div>

        <RunWorkflowActions
          :run="currentRun"
          :is-working="isWorking"
          @recalculate="void handleRecalculate()"
          @submit="void handleSubmit()"
          @approve="void handleApprove()"
        />
      </div>

      <div class="grid gap-3 sm:grid-cols-4">
        <div class="rounded-lg border p-4">
          <p class="text-xs text-muted-foreground">Pegawai</p>
          <p class="text-lg font-semibold">
            {{ currentRun.totals.employeeCount }}
          </p>
        </div>
        <div class="rounded-lg border p-4">
          <p class="text-xs text-muted-foreground">Bruto</p>
          <p class="text-lg font-semibold">
            {{ formatRupiah(currentRun.totals.gross) }}
          </p>
        </div>
        <div class="rounded-lg border p-4">
          <p class="text-xs text-muted-foreground">Potongan</p>
          <p class="text-lg font-semibold">
            {{ formatRupiah(currentRun.totals.deductions) }}
          </p>
        </div>
        <div class="rounded-lg border p-4">
          <p class="text-xs text-muted-foreground">Bersih</p>
          <p class="text-lg font-semibold">
            {{ formatRupiah(currentRun.totals.net) }}
          </p>
        </div>
      </div>

      <RecalculateComparison
        v-if="previousDraft"
        :comparison="previousDraft"
      />

      <div>
        <h2 class="mb-2 text-sm font-medium">Slip gaji</h2>
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Pegawai</TableHead>
              <TableHead>NIP</TableHead>
              <TableHead class="text-right">Bruto</TableHead>
              <TableHead class="text-right">Potongan</TableHead>
              <TableHead class="text-right">Bersih</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow
              v-for="slip in payslips"
              :key="slip.id"
              class="cursor-pointer"
              @click="openPayslip(slip.id)"
            >
              <TableCell>{{ slip.employee.displayName ?? '-' }}</TableCell>
              <TableCell class="text-xs">
                {{ slip.employee.identifier }}
              </TableCell>
              <TableCell class="text-right">
                {{ formatRupiah(slip.gross) }}
              </TableCell>
              <TableCell class="text-right">
                {{ formatRupiah(slip.deductions) }}
              </TableCell>
              <TableCell class="text-right">
                {{ formatRupiah(slip.net) }}
              </TableCell>
            </TableRow>

            <TableRow v-if="payslips.length === 0">
              <TableCell
                colspan="5"
                class="py-10 text-center text-muted-foreground"
              >
                Tidak ada slip gaji pada run ini.
              </TableCell>
            </TableRow>
          </TableBody>
        </Table>
      </div>
    </template>
  </div>
</template>
