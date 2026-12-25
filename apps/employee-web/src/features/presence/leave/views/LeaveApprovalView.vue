<script setup lang="ts">
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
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
  <div class="px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Persetujuan Izin &amp; Cuti</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-6"
      >
        <Alert
          v-if="isForbidden"
          variant="destructive"
        >
          <AlertTitle>Akses Terbatas</AlertTitle>
          <AlertDescription>
            Akun Anda memerlukan izin <code>leave-requests.read</code> untuk
            melihat daftar pengajuan izin.
          </AlertDescription>
        </Alert>

        <template v-else>
          <div class="flex flex-wrap items-center gap-3">
            <Select v-model="statusFilter">
              <SelectTrigger class="w-[180px]">
                <SelectValue placeholder="Filter status..." />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="PENDING">Menunggu Persetujuan</SelectItem>
                <SelectItem value="ALL">Semua Status</SelectItem>
              </SelectContent>
            </Select>
          </div>

          <DataTable
            :columns="tableColumns"
            :data="displayedData"
            :is-loading="requestsQuery.isPending.value"
            item-label="persetujuan izin/cuti"
          >
            <template #empty>
              <DataTableEmpty
                message="Tidak ada pengajuan izin yang perlu ditinjau."
              />
            </template>
          </DataTable>
        </template>

        <RejectLeaveDialog
          v-model:open="rejectOpen"
          :request-id="rejectTargetId"
          :is-saving="rejectMutation.isPending.value"
          @confirm="void handleConfirmReject($event)"
        />
      </CardContent>
    </Card>
  </div>
</template>
