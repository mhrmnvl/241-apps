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
import { createWorkPatternColumns } from '../components/workPatternColumns'
import WorkPatternFormDialog from '../components/WorkPatternFormDialog.vue'
import {
  useWorkPatternMutations,
  useWorkPatterns,
} from '../composables/useWorkPatterns'
import type { WorkPattern, WorkPatternDay } from '../types'

const { can } = useRoleGuard()
const patternsQuery = useWorkPatterns()
const { savePatternMutation, deletePatternMutation } = useWorkPatternMutations()

const showForm = ref(false)
const editing = ref<WorkPattern | null>(null)
const deleteDialogOpen = ref(false)
const deletingPattern = ref<WorkPattern | null>(null)

const patterns = computed(() => patternsQuery.data.value ?? [])

function startNew() {
  editing.value = null
  showForm.value = true
}

function startEdit(pattern: WorkPattern) {
  editing.value = pattern
  showForm.value = true
}

function requestDelete(pattern: WorkPattern) {
  deletingPattern.value = pattern
  deleteDialogOpen.value = true
}

async function handleSave(payload: {
  id?: string
  name: string
  graceMinutes: number
  isDefault: boolean
  days: WorkPatternDay[]
}) {
  try {
    await savePatternMutation.mutateAsync(payload)
    toast.success('Pola kerja disimpan.')
    showForm.value = false
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menyimpan pola kerja.')
  }
}

async function confirmDelete() {
  if (!deletingPattern.value) return
  try {
    await deletePatternMutation.mutateAsync(deletingPattern.value.id)
    toast.success('Pola kerja dihapus.')
    deleteDialogOpen.value = false
    showForm.value = false
    deletingPattern.value = null
  } catch (error: unknown) {
    notifyEmployeeError(error, 'Gagal menghapus pola kerja.')
  }
}

const tableColumns = computed(() =>
  createWorkPatternColumns({
    canUpdate: can('work-patterns.update'),
    canDelete: can('work-patterns.delete'),
    onEdit: startEdit,
    onDelete: requestDelete,
  }),
)
</script>

<template>
  <PageCard title="Pola Kerja">
    <template #actions>
      <Button
        v-if="can('work-patterns.create')"
        @click="startNew"
      >
        <Plus class="h-4 w-4" />
        Pola Baru
      </Button>
    </template>

    <ServiceUnavailable
      v-if="patternsQuery.isError.value"
      subject="Daftar pola kerja"
      message="Terjadi gangguan saat mengambil daftar pola kerja."
      :retry="() => void patternsQuery.refetch()"
      :is-retrying="patternsQuery.isFetching.value"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="patterns"
      :is-loading="patternsQuery.isPending.value"
      item-label="pola kerja"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada pola kerja." />
      </template>
    </DataTable>

    <template #dialogs>
      <WorkPatternFormDialog
        v-model:open="showForm"
        :editing="editing"
        :is-saving="savePatternMutation.isPending.value"
        :can-delete="can('work-patterns.delete')"
        @save="void handleSave($event)"
        @request-delete="requestDelete"
      />
      <ConfirmDialog
        v-model:open="deleteDialogOpen"
        title="Hapus Pola Kerja?"
        :description="`Apakah Anda yakin ingin menghapus pola kerja “${deletingPattern?.name ?? ''}”?`"
        confirm-label="Hapus"
        :busy="deletePatternMutation.isPending.value"
        destructive
        @confirm="void confirmDelete()"
      />
    </template>
  </PageCard>
</template>
