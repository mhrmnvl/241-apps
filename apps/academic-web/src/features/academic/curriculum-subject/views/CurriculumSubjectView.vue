<script setup lang="ts">
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { UnsavedChangesDialog } from '@mts241alikhlash/platform/layout'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import AddCurriculumSubjectDialog from '../components/AddCurriculumSubjectDialog.vue'
import { createCurriculumSubjectColumns } from '../components/curriculumSubjectColumns'
import { useCurriculumSubjects } from '../composables/useCurriculumSubjects'
import { useCurriculumSubjectDraft } from '../composables/useCurriculumSubjectDraft'
import type { CurriculumSubject } from '../types'

const route = useRoute()
const router = useRouter()
const { can } = useRoleGuard()

const curriculumId = computed(() =>
  typeof route.params.id === 'string' ? route.params.id : '',
)
const isAddDialogOpen = ref(false)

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
  defaultPassingScore,
  bulkUpdateCurriculumSubjects,
  bulkCreateCurriculumSubjects,
  deleteCurriculumSubject,
} = useCurriculumSubjects(curriculumId, isAddDialogOpen)
const draft = useCurriculumSubjectDraft(items, bulkUpdateCurriculumSubjects)
const changedCount = computed(() => draft.pending.value.rows.size)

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
    canUpdate: () => can('curriculum-subjects.update'),
    hasDeletePermission: can('curriculum-subjects.delete'),
    canDelete: () => changedCount.value === 0 && !draft.isSaving.value,
    isSaving: () => draft.isSaving.value,
    isChanged: (id) => draft.pending.value.rows.has(id),
    draft: (id) => draft.drafts.get(id),
    onEdit: draft.edit,
    onDelete: handleDelete,
  }),
)

async function handleBulkSave(subjectIds: string[]) {
  if (await bulkCreateCurriculumSubjects(subjectIds)) {
    isAddDialogOpen.value = false
  }
}
</script>

<template>
  <PageCard
    title="Mata Pelajaran Kurikulum"
    back-label="Kembali ke daftar kurikulum"
    @back="void router.push('/academic/curriculum')"
  >
    <template
      v-if="
        can('curriculum-subjects.create') &&
        !changedCount &&
        !draft.isSaving.value
      "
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

    <Alert
      v-if="draft.error.value"
      variant="destructive"
      role="alert"
    >
      <AlertDescription>{{ draft.error.value }}</AlertDescription>
    </Alert>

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
      hide-pagination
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

    <template
      v-if="changedCount"
      #footer
    >
      <span
        class="mr-auto text-sm text-muted-foreground"
        role="status"
        >{{ changedCount }} mapel diubah</span
      >
      <Button
        type="button"
        variant="outline"
        :disabled="draft.isSaving.value"
        @click="draft.cancel"
      >
        Batal
      </Button>
      <Button
        type="button"
        :disabled="draft.isSaving.value || draft.pending.value.invalid"
        @click="void draft.save()"
      >
        {{ draft.isSaving.value ? 'Menyimpan...' : 'Simpan' }}
      </Button>
    </template>

    <template #dialogs>
      <UnsavedChangesDialog
        :has-changes="changedCount > 0 || draft.isSaving.value"
      />

      <AddCurriculumSubjectDialog
        v-if="can('curriculum-subjects.create')"
        v-model:open="isAddDialogOpen"
        :subjects="subjects"
        :existing-subject-ids="existingSubjectIds"
        :can-read-subjects="canReadSubjects"
        :loading-subjects="isLoadingSubjects"
        :passing-score="defaultPassingScore"
        :saving="isSaving"
        @save="handleBulkSave"
      />
    </template>
  </PageCard>
</template>
