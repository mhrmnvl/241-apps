<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  extractUnconfiguredEmployees,
  notifyEmployeeError,
} from '@/shared/api/errorMessage'
import CreatePayrollRunDialog from '../components/CreatePayrollRunDialog.vue'
import { createPayrollRunColumns } from '../components/payrollRunColumns'
import {
  usePayrollRunMutations,
  usePayrollRuns,
} from '../composables/usePayrollRuns'
import type { CreatePayrollRunInput, PayrollRun } from '../types'

const router = useRouter()
const { can } = useRoleGuard()
const runsQuery = usePayrollRuns()
const { createMutation } = usePayrollRunMutations()
const dialogOpen = ref(false)

const runs = computed(() => runsQuery.data.value ?? [])

function handleViewDetail(run: PayrollRun) {
  void router.push({ name: 'PayrollRunDetail', params: { id: run.id } })
}

async function handleCreate(payload: CreatePayrollRunInput) {
  try {
    const run = await createMutation.mutateAsync(payload)
    toast.success('Perhitungan gaji berhasil dibuat.')
    dialogOpen.value = false
    await router.push({ name: 'PayrollRunDetail', params: { id: run.id } })
  } catch (error: unknown) {
    const missing = extractUnconfiguredEmployees(error)
    if (missing && missing.length > 0) {
      toast.error(
        `Belum punya komponen gaji: ${missing.join(', ')}. Tetapkan dulu, jangan dibayar nol.`,
      )
      return
    }
    notifyEmployeeError(error, 'Gagal menghitung penggajian.')
  }
}

const tableColumns = computed(() => createPayrollRunColumns(handleViewDetail))
</script>

<template>
  <div class="px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Perhitungan Gaji</CardTitle>
        <Button
          v-if="can('payroll-runs.create')"
          @click="dialogOpen = true"
        >
          <Plus class="h-4 w-4" />
          Hitung Bulan
        </Button>
      </CardHeader>

      <CardContent variant="standard">
        <DataTable
          :columns="tableColumns"
          :data="runs"
          :is-loading="runsQuery.isPending.value"
          item-label="perhitungan gaji"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada perhitungan gaji." />
          </template>
        </DataTable>
      </CardContent>
    </Card>

    <CreatePayrollRunDialog
      v-if="can('payroll-runs.create')"
      v-model:open="dialogOpen"
      :is-working="createMutation.isPending.value"
      @submit="handleCreate"
    />
  </div>
</template>
