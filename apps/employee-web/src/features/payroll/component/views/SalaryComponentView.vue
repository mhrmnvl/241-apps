<script setup lang="ts">
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { ConfirmDialog, DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { notifyEmployeeError } from '@/shared/api/errorMessage'
import SalaryComponentFormDialog from '../components/SalaryComponentFormDialog.vue'
import { createSalaryComponentColumns } from '../components/salaryComponentColumns'
import {
  useSalaryComponentMutations,
  useSalaryComponents,
} from '../composables/useSalaryComponents'
import type {
  CreateSalaryComponentInput,
  SalaryComponent,
  UpdateSalaryComponentInput,
} from '../types'

const { can } = useRoleGuard()
const listQuery = useSalaryComponents()
const { createMutation, updateMutation, deleteMutation } =
  useSalaryComponentMutations()

const dialogOpen = ref(false)
const editing = ref<SalaryComponent | null>(null)
const deleteDialogOpen = ref(false)
const deletingComponent = ref<SalaryComponent | null>(null)

const components = computed(() => listQuery.data.value ?? [])
const isSaving = computed(
  () => createMutation.isPending.value || updateMutation.isPending.value,
)

function startNew() {
  editing.value = null
  dialogOpen.value = true
}

function startEdit(component: SalaryComponent) {
  editing.value = component
  dialogOpen.value = true
}

function handleRequestRemove(component: SalaryComponent) {
  deletingComponent.value = component
  deleteDialogOpen.value = true
}

async function handleSubmit(
  payload: CreateSalaryComponentInput & UpdateSalaryComponentInput,
) {
  try {
    if (editing.value) {
      await updateMutation.mutateAsync({ id: editing.value.id, body: payload })
      toast.success('Komponen gaji diperbarui.')
    } else {
      await createMutation.mutateAsync(payload)
      toast.success('Komponen gaji ditambahkan.')
    }
    dialogOpen.value = false
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menyimpan komponen gaji.')
  }
}

async function confirmDelete() {
  if (!deletingComponent.value) return
  try {
    await deleteMutation.mutateAsync(deletingComponent.value.id)
    toast.success('Komponen gaji dihapus.')
    deleteDialogOpen.value = false
    deletingComponent.value = null
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menghapus komponen gaji.')
  }
}

const tableColumns = computed(() =>
  createSalaryComponentColumns({
    canUpdate: can('payroll-components.update'),
    canDelete: can('payroll-components.delete'),
    onEdit: startEdit,
    onRemove: handleRequestRemove,
  }),
)
</script>

<template>
  <div class="px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Komponen Gaji</CardTitle>
        <Button
          v-if="can('payroll-components.create')"
          @click="startNew"
        >
          <Plus class="h-4 w-4" />
          Tambah Komponen
        </Button>
      </CardHeader>

      <CardContent variant="standard">
        <DataTable
          :columns="tableColumns"
          :data="components"
          :is-loading="listQuery.isPending.value"
          item-label="komponen gaji"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada komponen gaji." />
          </template>
        </DataTable>
      </CardContent>
    </Card>

    <SalaryComponentFormDialog
      v-model:open="dialogOpen"
      :initial-data="editing"
      :is-saving="isSaving"
      @submit="handleSubmit"
    />

    <ConfirmDialog
      v-model:open="deleteDialogOpen"
      title="Hapus Komponen Gaji?"
      :description="`Apakah Anda yakin ingin menghapus komponen “${deletingComponent?.name ?? ''}”? Jika sudah dipakai penetapan gaji, pertimbangkan untuk menonaktifkannya saja.`"
      confirm-label="Hapus"
      :busy="deleteMutation.isPending.value"
      destructive
      @confirm="confirmDelete"
    />
  </div>
</template>
