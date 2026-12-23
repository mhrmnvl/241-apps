<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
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
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import {
  queryInt,
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import TeachingAssignmentFormDialog from '../components/TeachingAssignmentFormDialog.vue'
import { createTeachingAssignmentColumns } from '../components/teachingAssignmentColumns'
import { useTeachingAssignments } from '../composables/useTeachingAssignments'
import { EVERY_CLASSROOM } from '../constants/filters'
import type { TeachingAssignmentFormValues } from '../schemas/teachingAssignmentSchema'
import type { TeachingAssignment } from '../types'

const { can } = useRoleGuard()
const page = useQueryState('page', queryInt(1, 1))
const pageSize = useQueryState('limit', queryPageSize())
const selectedClassroomId = useQueryState(
  'classroomId',
  queryString(EVERY_CLASSROOM),
)

const state = useTeachingAssignments({ page, pageSize, selectedClassroomId })

const isFormOpen = ref(false)
const editingItem = ref<TeachingAssignment | null>(null)
const formError = ref<string | null>(null)

const classroomFilterOptions = computed(() => [
  { value: EVERY_CLASSROOM, label: 'Semua Kelas' },
  ...state.classrooms.value.map((cls) => ({
    value: cls.id,
    label: cls.code,
  })),
])

function openForm(item: TeachingAssignment | null) {
  editingItem.value = item
  formError.value = null
  isFormOpen.value = true
}

function handleClassroomChange(value: AcceptableValue) {
  if (typeof value !== 'string') return
  selectedClassroomId.value = value
  page.value = 1
}

async function handleDelete(
  item: TeachingAssignment,
  { closeAlert, setLoading }: DeleteActionCallbacks,
) {
  setLoading(true)
  if (await state.deleteTeachingAssignment(item.id)) closeAlert()
  setLoading(false)
}

const tableColumns = computed(() =>
  createTeachingAssignmentColumns({
    semesterLabels: state.semesterLabels.value,
    showActions:
      can('teaching-assignments.update') || can('teaching-assignments.delete'),
    canUpdate: can('teaching-assignments.update'),
    canDelete: can('teaching-assignments.delete'),
    onEdit: (item) => openForm(item),
    onDelete: handleDelete,
  }),
)

async function handleSubmit(values: TeachingAssignmentFormValues) {
  formError.value = null
  try {
    await state.saveTeachingAssignment(editingItem.value, values)
    isFormOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(
      error,
      'Gagal menyimpan penugasan mengajar.',
    )
  }
}

watch(isFormOpen, (open) => {
  if (!open) {
    editingItem.value = null
    formError.value = null
  }
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Penugasan Mengajar</CardTitle>
        <Button
          v-if="can('teaching-assignments.create')"
          type="button"
          @click="openForm(null)"
        >
          <Plus class="size-4" />
          Tambah
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-3 pb-4"
      >
        <Alert
          v-if="state.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat penugasan mengajar</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>
              Terjadi kesalahan saat mengambil daftar penugasan mengajar.
            </span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="void state.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="tableColumns"
          :data="state.items.value"
          :is-loading="state.isLoading.value"
          :total-items="state.totalItems.value"
          :page="page"
          :page-size="pageSize"
          item-label="penugasan mengajar"
          filter-column="employee"
          filter-placeholder="Cari guru..."
          @update:page="(next) => (page = next)"
          @update:page-size="
            (next) => {
              pageSize = next
              page = 1
            }
          "
        >
          <template #filters>
            <Select
              :model-value="selectedClassroomId"
              @update:model-value="handleClassroomChange"
            >
              <SelectTrigger class="w-[160px]">
                <SelectValue placeholder="Semua Kelas" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem
                  v-for="opt in classroomFilterOptions"
                  :key="opt.value"
                  :value="opt.value"
                >
                  {{ opt.label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </template>
          <template #empty>
            <DataTableEmpty
              message="Belum ada data penugasan mengajar terdaftar."
            />
          </template>
        </DataTable>

        <TeachingAssignmentFormDialog
          v-if="
            can('teaching-assignments.create') ||
            can('teaching-assignments.update')
          "
          v-model:open="isFormOpen"
          :employees="state.employees.value"
          :can-read-employees="state.canReadEmployees.value"
          :subjects="state.subjects.value"
          :classrooms="state.classrooms.value"
          :semesters="state.semesters.value"
          :edit-data="editingItem"
          :submitting="state.isSaving.value"
          :error-message="formError"
          @submit="handleSubmit"
        />
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
