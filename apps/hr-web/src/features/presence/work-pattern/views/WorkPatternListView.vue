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
    notifyHrError(error, 'Gagal menyimpan pola kerja.')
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
    notifyHrError(error, 'Gagal menghapus pola kerja.')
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
  <div class="px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Pola Kerja</CardTitle>
        <Button
          v-if="can('work-patterns.create')"
          @click="startNew"
        >
          <Plus class="h-4 w-4" />
          Pola Baru
        </Button>
      </CardHeader>

      <CardContent variant="standard">
        <DataTable
          :columns="tableColumns"
          :data="patterns"
          :is-loading="patternsQuery.isPending.value"
          item-label="pola kerja"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada pola kerja." />
          </template>
        </DataTable>

        <WorkPatternFormDialog
          v-model:open="showForm"
          :editing="editing"
          :is-saving="savePatternMutation.isPending.value"
          :can-delete="can('work-patterns.delete')"
          @save="void handleSave($event)"
          @request-delete="requestDelete"
        />

        <AlertDialog v-model:open="deleteDialogOpen">
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Hapus Pola Kerja?</AlertDialogTitle>
              <AlertDialogDescription>
                Apakah Anda yakin ingin menghapus pola kerja "<span
                  class="font-medium text-foreground"
                  >{{ deletingPattern?.name }}</span
                >"?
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
