<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import AddCurriculumSubjectDialog from '../components/AddCurriculumSubjectDialog.vue'
import CurriculumSubjectFormDialog from '../components/CurriculumSubjectFormDialog.vue'
import { createCurriculumSubjectColumns } from '../components/curriculumSubjectColumns'
import { useCurriculumSubjects } from '../composables/useCurriculumSubjects'
import type { CurriculumSubjectFormValues } from '../schemas/curriculumSubjectSchema'
import type { CurriculumSubject } from '../types'

const route = useRoute()
const router = useRouter()
const { can } = useRoleGuard()

const curriculumId = computed(() =>
  typeof route.params.id === 'string' ? route.params.id : '',
)
const isAddDialogOpen = ref(false)
const isEditDialogOpen = ref(false)
const editingItem = ref<CurriculumSubject | null>(null)
const formError = ref<string | null>(null)

const {
  items,
  subjects,
  canReadSubjects,
  curriculumName,
  curriculumAcademicYear,
  isLoading,
  isLoadingSubjects,
  isError,
  isFetching,
  isSaving,
  refetch,
  saveCurriculumSubject,
  bulkCreateCurriculumSubjects,
  deleteCurriculumSubject,
} = useCurriculumSubjects(curriculumId, isAddDialogOpen)

useBreadcrumbs(() => [
  { title: 'Akademik', href: '#' },
  { title: 'Kurikulum', href: '/academic/curriculum' },
  { title: curriculumName.value || 'Detail', href: route.path },
])

const existingSubjectIds = computed(() =>
  items.value.map((item) => item.subjectId),
)

async function handleDelete(
  item: CurriculumSubject,
  { closeAlert, setLoading }: DeleteActionCallbacks,
) {
  setLoading(true)
  if (await deleteCurriculumSubject(item.id)) closeAlert()
  setLoading(false)
}

const tableColumns = computed(() =>
  createCurriculumSubjectColumns({
    showActions:
      can('curriculum-subjects.update') || can('curriculum-subjects.delete'),
    canUpdate: can('curriculum-subjects.update'),
    canDelete: can('curriculum-subjects.delete'),
    onEdit: (item) => {
      editingItem.value = item
      formError.value = null
      isEditDialogOpen.value = true
    },
    onDelete: handleDelete,
  }),
)

async function handleSaveEdit(values: CurriculumSubjectFormValues) {
  if (!editingItem.value) return
  formError.value = null
  try {
    await saveCurriculumSubject(editingItem.value, values)
    isEditDialogOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(
      error,
      'Gagal menyimpan mata pelajaran kurikulum.',
    )
  }
}

async function handleBulkSave(subjectIds: string[]) {
  if (await bulkCreateCurriculumSubjects(subjectIds)) {
    isAddDialogOpen.value = false
  }
}

watch(isEditDialogOpen, (open) => {
  if (!open) {
    editingItem.value = null
    formError.value = null
  }
})
</script>

<template>
  <PageCard
    title="Mata Pelajaran Kurikulum"
    back-label="Kembali ke daftar kurikulum"
    @back="void router.push('/academic/curriculum')"
  >
    <template
      v-if="can('curriculum-subjects.create')"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        @click="isAddDialogOpen = true"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>

    <p
      v-if="curriculumName"
      class="text-muted-foreground"
    >
      Kurikulum: {{ curriculumName }} ({{ curriculumAcademicYear }})
    </p>

    <ServiceUnavailable
      v-if="isError"
      subject="Mata pelajaran kurikulum"
      message="Terjadi kesalahan saat mengambil daftar mata pelajaran kurikulum."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="items"
      :is-loading="isLoading"
      item-label="mata pelajaran kurikulum"
      filter-column="subject"
      filter-placeholder="Cari mata pelajaran..."
    >
      <template #empty>
        <DataTableEmpty
          message="Belum ada mata pelajaran terdaftar di kurikulum ini."
        />
      </template>
    </DataTable>

    <template #dialogs>
      <CurriculumSubjectFormDialog
        v-if="can('curriculum-subjects.update')"
        v-model:open="isEditDialogOpen"
        :edit-data="editingItem"
        :submitting="isSaving"
        :error-message="formError"
        @submit="handleSaveEdit"
      />

      <AddCurriculumSubjectDialog
        v-if="can('curriculum-subjects.create')"
        v-model:open="isAddDialogOpen"
        :subjects="subjects"
        :existing-subject-ids="existingSubjectIds"
        :can-read-subjects="canReadSubjects"
        :loading-subjects="isLoadingSubjects"
        :saving="isSaving"
        @save="handleBulkSave"
      />
    </template>
  </PageCard>
</template>
