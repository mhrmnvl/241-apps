<script setup lang="ts">
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  ConfirmDialog,
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { notifyEmployeeError } from '@/shared/api/errorMessage'
import { createLeaveTypeColumns } from '../components/leaveTypeColumns'
import LeaveTypeFormDialog from '../components/LeaveTypeFormDialog.vue'
import {
  useLeaveTypeMutations,
  useLeaveTypes,
} from '../composables/useLeaveTypes'
import type {
  CreateLeaveTypeInput,
  LeaveType,
  UpdateLeaveTypeInput,
} from '../types'

const { can } = useRoleGuard()
const listQuery = useLeaveTypes(true)
const { createMutation, updateMutation, deleteMutation } =
  useLeaveTypeMutations()

const dialogOpen = ref(false)
const editing = ref<LeaveType | null>(null)
const deleteDialogOpen = ref(false)
const deletingTarget = ref<LeaveType | null>(null)

const leaveTypes = computed(() => listQuery.data.value ?? [])
const isSaving = computed(
  () => createMutation.isPending.value || updateMutation.isPending.value,
)

function startNew() {
  editing.value = null
  dialogOpen.value = true
}

function startEdit(type: LeaveType) {
  editing.value = type
  dialogOpen.value = true
}

function requestDelete(type: LeaveType) {
  deletingTarget.value = type
  deleteDialogOpen.value = true
}

async function handleSubmit(
  payload: CreateLeaveTypeInput & UpdateLeaveTypeInput,
) {
  try {
    if (editing.value) {
      await updateMutation.mutateAsync({ id: editing.value.id, body: payload })
      toast.success('Jenis izin/cuti diperbarui.')
    } else {
      await createMutation.mutateAsync(payload)
      toast.success('Jenis izin/cuti ditambahkan.')
    }
    dialogOpen.value = false
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menyimpan jenis izin/cuti.')
  }
}

async function confirmDelete() {
  if (!deletingTarget.value) return
  try {
    await deleteMutation.mutateAsync(deletingTarget.value.id)
    toast.success('Jenis izin/cuti dihapus.')
    deleteDialogOpen.value = false
    deletingTarget.value = null
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menghapus jenis izin/cuti.')
  }
}

const tableColumns = computed(() =>
  createLeaveTypeColumns({
    canUpdate: can('leave-types.update'),
    canDelete: can('leave-types.delete'),
    onEdit: startEdit,
    onDelete: requestDelete,
  }),
)
</script>

<template>
  <PageCard title="Jenis Izin & Cuti">
    <template #actions>
      <Button
        v-if="can('leave-types.create')"
        @click="startNew"
      >
        <Plus class="h-4 w-4" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="listQuery.isError.value"
      subject="Daftar jenis izin dan cuti"
      message="Terjadi gangguan saat mengambil daftar jenis izin dan cuti."
      :retry="() => void listQuery.refetch()"
      :is-retrying="listQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="leaveTypes"
      :is-loading="listQuery.isPending.value"
      item-label="jenis izin/cuti"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada jenis izin atau cuti." />
      </template>
    </DataTable>

    <template #dialogs>
      <LeaveTypeFormDialog
        v-model:open="dialogOpen"
        :initial-data="editing"
        :is-saving="isSaving"
        @submit="void handleSubmit($event)"
      />
      <ConfirmDialog
        v-model:open="deleteDialogOpen"
        title="Hapus Jenis Izin / Cuti?"
        :description="`Hapus “${deletingTarget?.name ?? ''}”? Jika sudah dipakai pengajuan, nonaktifkan saja.`"
        confirm-label="Hapus"
        :busy="deleteMutation.isPending.value"
        destructive
        @confirm="void confirmDelete()"
      />
    </template>
  </PageCard>
</template>
