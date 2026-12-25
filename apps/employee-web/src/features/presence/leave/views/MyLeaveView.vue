<script setup lang="ts">
import { computed, ref } from 'vue'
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
import { isHttpStatus, notifyEmployeeError } from '@/shared/api/errorMessage'
import { useLeaveTypes } from '../../leave-type/composables/useLeaveTypes'
import { createMyLeaveColumns } from '../components/myLeaveColumns'
import SubmitLeaveDialog from '../components/SubmitLeaveDialog.vue'
import {
  useLeaveMutations,
  useMyLeaveBalances,
  useMyLeaves,
} from '../composables/useLeaves'
import type { CreateLeaveRequestInput } from '../types'

const { can } = useRoleGuard()
const open = ref(false)
const leavesQuery = useMyLeaves()
const balancesQuery = useMyLeaveBalances()
const leaveTypesQuery = useLeaveTypes(
  false,
  () => open.value || can('leave-types.read'),
)
const { submitMutation, withdrawMutation } = useLeaveMutations()

const myRequests = computed(() => leavesQuery.data.value ?? [])
const balances = computed(() => balancesQuery.data.value ?? [])
const employeeTypes = computed(() =>
  (leaveTypesQuery.data.value ?? []).filter(
    (type) => type.isActive && type.appliesTo === 'EMPLOYEE',
  ),
)
const typesForbidden = computed(
  () =>
    leaveTypesQuery.isError.value &&
    isHttpStatus(leaveTypesQuery.error.value, 403),
)

async function handleSubmit(payload: CreateLeaveRequestInput) {
  try {
    await submitMutation.mutateAsync(payload)
    toast.success('Pengajuan izin/cuti dikirim.')
    open.value = false
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal mengirim pengajuan izin/cuti.')
  }
}

async function handleWithdraw(id: string) {
  try {
    await withdrawMutation.mutateAsync(id)
    toast.success('Pengajuan izin/cuti ditarik.')
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menarik pengajuan izin/cuti.')
  }
}

const tableColumns = computed(() =>
  createMyLeaveColumns(can('leave-requests.create'), (id) => {
    void handleWithdraw(id)
  }),
)
</script>

<template>
  <PageCard title="Izin & Cuti Saya">
    <template #actions>
      <Button
        v-if="can('leave-requests.create')"
        @click="open = true"
      >
        <Plus class="h-4 w-4" />
        Ajukan Izin
      </Button>
    </template>

    <div
      v-if="balances.length > 0"
      class="grid gap-3 sm:grid-cols-3"
    >
      <div
        v-for="balance in balances"
        :key="balance.leaveTypeId"
        class="rounded-xl border bg-card p-4 shadow-sm"
      >
        <p class="text-xs font-medium text-muted-foreground">
          {{ balance.name }}
        </p>
        <p class="mt-2 text-2xl font-semibold text-foreground">
          {{ balance.remaining }} hari
        </p>
        <div class="mt-2 flex gap-4 text-xs text-muted-foreground">
          <span>
            Kuota:
            <strong class="font-semibold text-foreground">
              {{ balance.quota }} hari
            </strong>
          </span>
          <span>
            Terpakai:
            <strong class="font-semibold text-foreground">
              {{ balance.used }} hari
            </strong>
          </span>
        </div>
      </div>
    </div>

    <ServiceUnavailable
      v-if="leavesQuery.isError.value"
      subject="Daftar pengajuan izin"
      message="Terjadi gangguan saat mengambil daftar pengajuan izin."
      :retry="() => void leavesQuery.refetch()"
      :is-retrying="leavesQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="myRequests"
      :is-loading="leavesQuery.isPending.value"
      item-label="pengajuan izin/cuti"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada pengajuan izin atau cuti." />
      </template>
    </DataTable>

    <template #dialogs>
      <SubmitLeaveDialog
        v-if="can('leave-requests.create')"
        v-model:open="open"
        :employee-types="employeeTypes"
        :types-forbidden="typesForbidden"
        :is-saving="submitMutation.isPending.value"
        @submit="void handleSubmit($event)"
      />
    </template>
  </PageCard>
</template>
