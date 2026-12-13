<script setup lang="ts">
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button, buttonVariants } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { notifyHrError } from '@/shared/api/errorMessage'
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
    notifyHrError(error, 'Gagal menyimpan jenis izin/cuti.')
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
    notifyHrError(error, 'Gagal menghapus jenis izin/cuti.')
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
  <div class="px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Jenis Izin &amp; Cuti</CardTitle>
        <Button
          v-if="can('leave-types.create')"
          @click="startNew"
        >
          <Plus class="h-4 w-4" />
          Tambah
        </Button>
      </CardHeader>

      <CardContent variant="standard">
        <DataTable
          :columns="tableColumns"
          :data="leaveTypes"
          :is-loading="listQuery.isPending.value"
          item-label="jenis izin/cuti"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada jenis izin atau cuti." />
          </template>
        </DataTable>

        <LeaveTypeFormDialog
          v-model:open="dialogOpen"
          :initial-data="editing"
          :is-saving="isSaving"
          @submit="void handleSubmit($event)"
        />

        <AlertDialog v-model:open="deleteDialogOpen">
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Hapus Jenis Izin / Cuti?</AlertDialogTitle>
              <AlertDialogDescription>
                Hapus "<span class="font-medium text-foreground">{{
                  deletingTarget?.name
                }}</span
                >"? Jika sudah dipakai pengajuan, nonaktifkan saja.
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Batal</AlertDialogCancel>
              <AlertDialogAction
                :class="buttonVariants({ variant: 'destructive' })"
                @click="void confirmDelete()"
              >
                Hapus
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </CardContent>
    </Card>
  </div>
</template>
