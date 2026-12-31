<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { watchDebounced } from '@vueuse/core'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import GradeFormDialog from '../components/GradeFormDialog.vue'
import { createGradeColumns } from '../components/gradeColumns'
import { useGrades } from '../composables/useGrades'
import type { GradeFormValues } from '../schemas/gradeSchema'
import type { Grade } from '../types'

const { can } = useRoleGuard()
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
  grades,
  isLoading,
  isError,
  isFetching,
  isSaving,
  refetch,
  saveGrade,
  deleteGrade,
} = useGrades(debouncedSearch)

const isFormOpen = ref(false)
const editingItem = ref<Grade | null>(null)
const formError = ref<string | null>(null)

function openForm(item: Grade | null) {
  editingItem.value = item
  formError.value = null
  isFormOpen.value = true
}

async function handleDelete(
  grade: Grade,
  { closeAlert, setLoading, setError }: DeleteActionCallbacks,
) {
  setLoading(true)
  if (await deleteGrade(grade.id, setError)) closeAlert()
  setLoading(false)
}

const tableColumns = computed(() =>
  createGradeColumns({
    showActions: can('classrooms.update') || can('classrooms.delete'),
    canUpdate: can('classrooms.update'),
    canDelete: can('classrooms.delete'),
    onEdit: (item) => openForm(item),
    onDelete: handleDelete,
  }),
)

async function handleSubmit(values: GradeFormValues) {
  formError.value = null
  try {
    await saveGrade(editingItem.value, values)
    isFormOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal menyimpan tingkat kelas.')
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
  <PageCard title="Tingkat Kelas">
    <template
      v-if="can('classrooms.create')"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        @click="openForm(null)"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Data tingkat kelas"
      message="Terjadi kesalahan saat mengambil daftar tingkat kelas."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="grades"
      :is-loading="isLoading"
      item-label="tingkat kelas"
    >
      <template #search>
        <SearchInput
          v-model="searchKeyword"
          label="Cari tingkat kelas"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada data tingkat kelas terdaftar." />
      </template>
    </DataTable>

    <template #dialogs>
      <GradeFormDialog
        v-if="can('classrooms.create') || can('classrooms.update')"
        v-model:open="isFormOpen"
        :edit-data="editingItem"
        :submitting="isSaving"
        :error-message="formError"
        @submit="handleSubmit"
      />
    </template>
  </PageCard>
</template>
