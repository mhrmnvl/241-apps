<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { Copy, Plus } from '@lucide/vue'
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
import RolloverSemesterDialog from '../components/RolloverSemesterDialog.vue'
import SemesterConfirmDialogs from '../components/SemesterConfirmDialogs.vue'
import SemesterFormDialog from '../components/SemesterFormDialog.vue'
import { createSemesterColumns } from '../components/semesterColumns'
import { useSemesters } from '../composables/useSemesters'
import { suggestRollover } from '../logic/suggestRollover'
import type { RolloverSuggestion } from '../logic/suggestRollover'
import type { SemesterFormValues } from '../schemas/semesterSchema'
import type { Semester } from '../types'

const { can } = useRoleGuard()
const semesterState = useSemesters()

const isFormOpen = ref(false)
const isRolloverOpen = ref(false)
const editingItem = ref<Semester | null>(null)
const formError = ref<string | null>(null)
const confirmAction = ref<{
  type: 'activate' | 'deactivate'
  item: Semester
} | null>(null)
const rolloverSuggestion = ref<RolloverSuggestion | null>(null)

function openForm(semester: Semester | null) {
  editingItem.value = semester
  formError.value = null
  isFormOpen.value = true
}

function openRollover() {
  semesterState.clearRolloverSummary()
  isRolloverOpen.value = true
}

async function handleDelete(
  semester: Semester,
  { closeAlert, setLoading }: DeleteActionCallbacks,
) {
  setLoading(true)
  if (await semesterState.deleteSemester(semester.id)) closeAlert()
  setLoading(false)
}

const tableColumns = computed(() =>
  createSemesterColumns({
    showActions: can('semesters.update') || can('semesters.delete'),
    canUpdate: can('semesters.update'),
    canDelete: can('semesters.delete'),
    onEdit: (item) => openForm(item),
    onDelete: handleDelete,
    onActivate: (item) => {
      confirmAction.value = { type: 'activate', item }
    },
    onDeactivate: (item) => {
      confirmAction.value = { type: 'deactivate', item }
    },
  }),
)

async function handleSubmit(values: SemesterFormValues) {
  formError.value = null
  try {
    await semesterState.saveSemester(editingItem.value, values)
    isFormOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal menyimpan semester.')
  }
}

async function handleConfirmAction() {
  if (!confirmAction.value) return
  const { type, item } = confirmAction.value
  const fresh = await semesterState.toggleSemesterStatus(type, item.id)
  if (fresh && type === 'activate' && can('semesters.create')) {
    const activated = fresh.find((row) => row.id === item.id)
    rolloverSuggestion.value = suggestRollover(activated, fresh)
  }
  confirmAction.value = null
}

async function acceptRolloverSuggestion() {
  const suggestion = rolloverSuggestion.value
  if (!suggestion) return
  try {
    await semesterState.rolloverSemester({
      sourceSemesterId: suggestion.source.id,
      targetSemesterId: suggestion.target.id,
    })
  } finally {
    rolloverSuggestion.value = null
  }
}

watch(isFormOpen, (open) => {
  if (!open) {
    editingItem.value = null
    formError.value = null
  }
})

watch(isRolloverOpen, (open) => {
  if (!open) semesterState.clearRolloverSummary()
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Semester</CardTitle>
        <div
          v-if="can('semesters.create')"
          class="flex w-full items-center justify-end gap-2 sm:w-auto"
        >
          <Button
            type="button"
            variant="outline"
            @click="openRollover"
          >
            <Copy class="size-4" />
            Salin Data
          </Button>
          <Button
            type="button"
            @click="openForm(null)"
          >
            <Plus class="size-4" />
            Tambah
          </Button>
        </div>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-3 pb-4"
      >
        <Alert
          v-if="semesterState.isError.value"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat data semester</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar semester.</span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="void semesterState.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <DataTable
          v-else
          mobile="cards"
          :columns="tableColumns"
          :data="semesterState.semesters.value"
          :is-loading="semesterState.isLoading.value"
          item-label="semester"
          filter-column="type"
          filter-placeholder="Cari semester (Ganjil/Genap)..."
        >
          <template #empty>
            <DataTableEmpty message="Belum ada data semester terdaftar." />
          </template>
        </DataTable>

        <SemesterFormDialog
          v-if="can('semesters.create') || can('semesters.update')"
          v-model:open="isFormOpen"
          :academic-years="semesterState.academicYears.value"
          :semester-types="semesterState.semesterTypes.value"
          :can-read-semester-types="semesterState.canReadSemesterTypes.value"
          :edit-data="editingItem"
          :submitting="semesterState.isSaving.value"
          :error-message="formError"
          @submit="handleSubmit"
        />

        <RolloverSemesterDialog
          v-if="can('semesters.create')"
          v-model:open="isRolloverOpen"
          :semesters="semesterState.semesters.value"
          :is-rolling-over="semesterState.isRollingOver.value"
          :rollover-summary="semesterState.rolloverSummary.value"
          @rollover="semesterState.rolloverSemester"
        />
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>

  <SemesterConfirmDialogs
    :confirm-action="confirmAction"
    :rollover-suggestion="rolloverSuggestion"
    :is-processing="semesterState.isToggling.value"
    :is-rolling-over="semesterState.isRollingOver.value"
    @cancel-confirm="confirmAction = null"
    @accept-confirm="handleConfirmAction"
    @dismiss-suggestion="rolloverSuggestion = null"
    @accept-suggestion="acceptRolloverSuggestion"
  />
</template>
