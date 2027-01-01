<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { AcademicPeriodSelects } from '@mts241alikhlash/platform/period'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { watchDebounced } from '@vueuse/core'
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

const search = useQueryState('search', queryString(''))
const searchInput = ref(search.value)

const state = useTeachingAssignments({
  page,
  pageSize,
  selectedClassroomId,
  search,
})

watchDebounced(
  searchInput,
  (value) => {
    search.value = value
    page.value = 1
  },
  { debounce: 400 },
)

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

function changeSemester(id: string) {
  if (id === state.period.semesterId.value) return
  state.period.selected.value = id
  handleClassroomChange(EVERY_CLASSROOM)
}

function handleClassroomChange(value: string) {
  selectedClassroomId.value = value
  page.value = 1
}

async function handleDelete(
  item: TeachingAssignment,
  { closeAlert, setLoading, setError }: DeleteActionCallbacks,
) {
  setLoading(true)
  if (await state.deleteTeachingAssignment(item.id, setError)) closeAlert()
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
  <PageCard title="Penugasan Mengajar">
    <template
      v-if="can('teaching-assignments.create')"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        :disabled="!state.period.ready.value"
        @click="openForm(null)"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="state.isError.value"
      subject="Penugasan mengajar"
      message="Terjadi kesalahan saat mengambil daftar penugasan mengajar."
      :retry="() => void state.refetch()"
      :is-retrying="state.isFetching.value"
    />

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
      @update:page="(next) => (page = next)"
      @update:page-size="
        (next) => {
          pageSize = next
          page = 1
        }
      "
    >
      <template #filters>
        <AcademicPeriodSelects
          v-if="state.period.canRead.value"
          :semester-id="state.period.semesterId.value"
          :semesters="state.period.semesters.value"
          @update:semester-id="changeSemester"
        />
        <SelectFilter
          :model-value="selectedClassroomId"
          label="Kelas"
          :options="classroomFilterOptions"
          @update:model-value="handleClassroomChange"
        />
      </template>
      <template
        v-if="state.canReadAll.value"
        #search
      >
        <SearchInput
          v-model="searchInput"
          label="Cari guru"
        />
      </template>
      <template #empty>
        <DataTableEmpty
          :message="
            search.trim()
              ? 'Tidak ada penugasan untuk guru yang dicari.'
              : 'Belum ada data penugasan mengajar terdaftar.'
          "
        />
      </template>
    </DataTable>

    <template #dialogs>
      <TeachingAssignmentFormDialog
        v-if="
          can('teaching-assignments.create') ||
          can('teaching-assignments.update')
        "
        v-model:open="isFormOpen"
        :employees="state.employees.value"
        :can-read-employees="state.canReadEmployees.value"
        :classrooms="state.classrooms.value"
        :semesters="state.period.semesters.value"
        :semester-id="state.period.semesterId.value"
        :edit-data="editingItem"
        :submitting="state.isSaving.value"
        :error-message="formError"
        @submit="handleSubmit"
      />
    </template>
  </PageCard>
</template>
