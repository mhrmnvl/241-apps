<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { BackButton, DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke daftar kurikulum"
            @click="void router.push('/academic/curriculum')"
          />
          <div class="grid gap-0.5">
            <CardTitle size="lg">Mata Pelajaran Kurikulum</CardTitle>
            <CardDescription v-if="curriculumName">
              Kurikulum: {{ curriculumName }} ({{ curriculumAcademicYear }})
            </CardDescription>
          </div>
        </div>
        <Button
          v-if="can('curriculum-subjects.create')"
          type="button"
          @click="isAddDialogOpen = true"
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
          <AlertTitle>Gagal memuat mata pelajaran kurikulum</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>
              Terjadi kesalahan saat mengambil daftar mata pelajaran kurikulum.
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
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
