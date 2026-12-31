<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { watchDebounced } from '@vueuse/core'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { academicYearFilterOptions } from '@/features/academic/shared/filterOptions'
import ClassroomFormDialog from '../components/ClassroomFormDialog.vue'
import { createClassroomColumns } from '../components/classroomColumns'
import { useClassrooms } from '../composables/useClassrooms'
import type { ClassroomFormValues } from '../schemas/classroomSchemas'
import type { Classroom } from '../types'

const router = useRouter()
const { can } = useRoleGuard()
const selectedAcademicYearId = useQueryState('academicYearId', queryString(''))
const searchKeyword = ref('')
const debouncedSearch = ref('')

watchDebounced(
  searchKeyword,
  (value) => {
    debouncedSearch.value = value.trim()
  },
  { debounce: 400 },
)

const {
  classrooms,
  academicYears,
  grades,
  activeSemesterId,
  isLoading,
  isError,
  isFetching,
  isSaving,
  refetch,
  saveClassroom,
  deleteClassroom,
} = useClassrooms(selectedAcademicYearId, debouncedSearch)

const isFormOpen = ref(false)
const formError = ref<string | null>(null)

async function handleDelete(
  classroom: Classroom,
  { closeAlert, setLoading, setError }: DeleteActionCallbacks,
) {
  setLoading(true)
  if (await deleteClassroom(classroom.id, setError)) closeAlert()
  setLoading(false)
}

const academicYearOptions = computed(() =>
  academicYearFilterOptions(academicYears.value),
)

const tableColumns = computed(() =>
  createClassroomColumns({
    activeSemesterId: activeSemesterId.value,
    showActions: true,
    canDelete: can('classrooms.delete'),
    onManage: (item) => {
      void router.push({ name: 'classroom-manage', params: { id: item.id } })
    },
    onDelete: handleDelete,
  }),
)

async function handleSubmit(values: ClassroomFormValues) {
  formError.value = null
  try {
    await saveClassroom(null, values)
    isFormOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal menyimpan kelas.')
  }
}

watch(isFormOpen, (open) => {
  if (!open) formError.value = null
})
</script>

<template>
  <PageCard title="Kelas">
    <template
      v-if="can('classrooms.create')"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        @click="isFormOpen = true"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Kelas"
      message="Terjadi kesalahan saat mengambil daftar kelas."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="classrooms"
      :is-loading="isLoading"
      item-label="kelas"
    >
      <template #filters>
        <SelectFilter
          :model-value="
            academicYears.some(
              (year) => year.isActive && year.id === selectedAcademicYearId,
            )
              ? ''
              : selectedAcademicYearId
          "
          label="Tahun Ajaran"
          :options="academicYearOptions"
          @update:model-value="selectedAcademicYearId = $event"
        />
      </template>
      <template #search>
        <SearchInput
          v-model="searchKeyword"
          label="Cari kelas"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada data kelas terdaftar." />
      </template>
    </DataTable>

    <template #dialogs>
      <ClassroomFormDialog
        v-if="can('classrooms.create')"
        v-model:open="isFormOpen"
        :academic-years="academicYears"
        :grades="grades"
        :submitting="isSaving"
        :error-message="formError"
        @submit="handleSubmit"
      />
    </template>
  </PageCard>
</template>
