<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { watchDebounced } from '@vueuse/core'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
    formError.value = readServiceError(
      error,
      'Gagal menyimpan mata pelajaran.',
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
        <CardTitle size="lg">Mata Pelajaran</CardTitle>
        <Button
          v-if="can('subjects.create')"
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
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat data mata pelajaran</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>
              Terjadi kesalahan saat mengambil daftar mata pelajaran.
            </span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              @click="void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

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
            <DataTableEmpty
              message="Belum ada data mata pelajaran terdaftar."
            />
          </template>
        </DataTable>

        <SubjectFormDialog
          v-if="can('subjects.create') || can('subjects.update')"
          v-model:open="isFormOpen"
          :edit-data="editingItem"
          :submitting="isSaving"
          :error-message="formError"
          @submit="handleSubmit"
        />
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
