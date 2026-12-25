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
import SubjectFormDialog from '../components/SubjectFormDialog.vue'
import { createSubjectColumns } from '../components/subjectColumns'
import { useSubjects } from '../composables/useSubjects'
import type { SubjectFormValues } from '../schemas/subjectSchema'
import type { Subject } from '../types'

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
  subjects,
  isLoading,
  isError,
  isFetching,
  isSaving,
  refetch,
  saveSubject,
  deleteSubject,
} = useSubjects(debouncedSearch)

const isFormOpen = ref(false)
const editingItem = ref<Subject | null>(null)
const formError = ref<string | null>(null)

function openForm(item: Subject | null) {
  editingItem.value = item
  formError.value = null
  isFormOpen.value = true
}

async function handleDelete(
  subject: Subject,
  { closeAlert, setLoading }: DeleteActionCallbacks,
) {
  setLoading(true)
  if (await deleteSubject(subject.id)) closeAlert()
  setLoading(false)
}

const tableColumns = computed(() =>
  createSubjectColumns({
    showActions: can('subjects.update') || can('subjects.delete'),
    canUpdate: can('subjects.update'),
    canDelete: can('subjects.delete'),
    onEdit: (item) => openForm(item),
    onDelete: handleDelete,
  }),
)

async function handleSubmit(values: SubjectFormValues) {
  formError.value = null
  try {
    await saveSubject(editingItem.value, values)
    isFormOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal menyimpan mata pelajaran.')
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
  <PageCard title="Mata Pelajaran">
    <template
      v-if="can('subjects.create')"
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
      subject="Data mata pelajaran"
      message="Terjadi kesalahan saat mengambil daftar mata pelajaran."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="subjects"
      :is-loading="isLoading"
      item-label="mata pelajaran"
    >
      <template #header-right>
        <SearchInput
          v-model="searchKeyword"
          label="Cari mata pelajaran"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada data mata pelajaran terdaftar." />
      </template>
    </DataTable>

    <template #dialogs>
      <SubjectFormDialog
        v-if="can('subjects.create') || can('subjects.update')"
        v-model:open="isFormOpen"
        :edit-data="editingItem"
        :submitting="isSaving"
        :error-message="formError"
        @submit="handleSubmit"
      />
    </template>
  </PageCard>
</template>
