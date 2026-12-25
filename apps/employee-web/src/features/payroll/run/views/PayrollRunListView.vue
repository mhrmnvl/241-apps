<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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
  <PageCard title="Perhitungan Gaji">
    <template #actions>
      <Button
        v-if="can('payroll-runs.create')"
        @click="dialogOpen = true"
      >
        <Plus class="h-4 w-4" />
        Hitung Bulan
      </Button>
    </template>

    <ServiceUnavailable
      v-if="runsQuery.isError.value"
      subject="Daftar perhitungan gaji"
      message="Terjadi gangguan saat mengambil daftar perhitungan gaji."
      :retry="() => void runsQuery.refetch()"
      :is-retrying="runsQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="runs"
      :is-loading="runsQuery.isPending.value"
      item-label="perhitungan gaji"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada perhitungan gaji." />
      </template>
    </DataTable>

    <template #dialogs>
      <CreatePayrollRunDialog
        v-if="can('payroll-runs.create')"
        v-model:open="dialogOpen"
        :is-working="createMutation.isPending.value"
        @submit="handleCreate"
      />
    </template>
  </PageCard>
</template>
