<script setup lang="ts">
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { isHttpStatus, notifyEmployeeError } from '@/shared/api/errorMessage'
import { createLeaveApprovalColumns } from '../components/leaveApprovalColumns'
import RejectLeaveDialog from '../components/RejectLeaveDialog.vue'
import { useLeaveMutations, useLeaveRequests } from '../composables/useLeaves'

const authStore = useAuthStore()
const statusFilter = ref<'PENDING' | 'ALL'>('PENDING')
const rejectOpen = ref(false)
const rejectTargetId = ref('')

const requestsQuery = useLeaveRequests()
const { approveMutation, rejectMutation } = useLeaveMutations()

const isSaving = computed(
  () => approveMutation.isPending.value || rejectMutation.isPending.value,
)
const requests = computed(() => requestsQuery.data.value ?? [])
const displayedData = computed(() =>
  statusFilter.value === 'ALL'
    ? requests.value
    : requests.value.filter((req) => req.status === 'PENDING'),
)
const isForbidden = computed(
  () =>
    requestsQuery.isError.value && isHttpStatus(requestsQuery.error.value, 403),
)

function handleOpenReject(id: string) {
  rejectTargetId.value = id
  rejectOpen.value = true
}

async function handleApprove(id: string) {
  try {
    await approveMutation.mutateAsync(id)
    toast.success('Pengajuan izin/cuti disetujui.')
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menyetujui pengajuan.')
  }
}

async function handleConfirmReject(payload: { id: string; reason: string }) {
  try {
    await rejectMutation.mutateAsync(payload)
    toast.success('Pengajuan izin/cuti ditolak.')
    rejectOpen.value = false
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menolak pengajuan.')
  }
}

const tableColumns = computed(() =>
  createLeaveApprovalColumns(
    (id) => void handleApprove(id),
    handleOpenReject,
    isSaving.value,
    authStore.user?.id ?? null,
  ),
)
</script>

<template>
  <PageCard title="Persetujuan Izin & Cuti">
    <Alert
      v-if="isForbidden"
      variant="destructive"
    >
      <AlertTitle>Akses Terbatas</AlertTitle>
      <AlertDescription>
        Akun Anda memerlukan izin <code>leave-requests.read</code> untuk melihat
        daftar pengajuan izin.
      </AlertDescription>
    </Alert>

    <template v-else>
      <ServiceUnavailable
        v-if="requestsQuery.isError.value"
        subject="Daftar pengajuan izin"
        message="Terjadi gangguan saat mengambil daftar pengajuan izin."
        :retry="() => void requestsQuery.refetch()"
        :is-retrying="requestsQuery.isFetching.value"
      />

      <DataTable
        v-else
        mobile="cards"
        :columns="tableColumns"
        :data="displayedData"
        :is-loading="requestsQuery.isPending.value"
        item-label="persetujuan izin/cuti"
      >
        <template #filters>
          <SelectFilter
            v-model="statusFilter"
            label="Status"
            :options="[
              { value: 'PENDING', label: 'Menunggu Persetujuan' },
              { value: 'ALL', label: 'Semua Status' },
            ]"
          />
        </template>
        <template #empty>
          <DataTableEmpty
            message="Tidak ada pengajuan izin yang perlu ditinjau."
          />
        </template>
      </DataTable>
    </template>

    <template #dialogs>
      <RejectLeaveDialog
        v-model:open="rejectOpen"
        :request-id="rejectTargetId"
        :is-saving="rejectMutation.isPending.value"
        @confirm="void handleConfirmReject($event)"
      />
    </template>
  </PageCard>
</template>
