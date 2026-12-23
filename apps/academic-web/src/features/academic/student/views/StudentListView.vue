<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, SearchInput } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { watchDebounced } from '@vueuse/core'
import { toast } from 'vue-sonner'
import {
  ImportExportActions,
  ImportExportDialog,
} from '@mts241alikhlash/platform/import-export'
import { ImportPreviewDialog } from '@mts241alikhlash/platform/import-preview'
import { studentProfilePath } from '@/shared/profileRoute'
import EditStudentIdentityDialog from '../components/EditStudentIdentityDialog.vue'
import StudentFilterDialog from '../components/StudentFilterDialog.vue'
import { createStudentColumns } from '../components/studentColumns'
import { useStudentImportExport } from '../composables/useStudentImportExport'
import { useStudents } from '../composables/useStudents'
import { studentImportExportLabels } from '../importExportLabels'
import { studentImportColumns } from '../importPreviewColumns'

const router = useRouter()
const { can } = useRoleGuard()
const {
  students,
  totalStudents,
  isLoading,
  grades,
  classrooms,
  canReadClassrooms,
  page,
  pageSize,
  search,
  gradeId,
  classroomId,
  sort,
  setSort,
  deleteStudent,
  invalidateStudents,
} = useStudents()

const canImport = computed(
  () => can('students.create') && can('students.update'),
)
const isPersonalOpen = ref(false)
const editingStudentId = ref('')
const searchInput = ref(search.value)

watchDebounced(
  searchInput,
  (val) => {
    search.value = val
    page.value = 1
  },
  { debounce: 400 },
)

const importExport = useStudentImportExport({
  search,
  classroomId,
  onImportSuccess: invalidateStudents,
})

const columns = computed(() =>
  createStudentColumns(
    {
      canReadProfiles: can('profiles.read'),
      canUpdate: can('students.update'),
      canDelete: can('students.delete'),
      onViewDetail: (student) => {
        void router.push(studentProfilePath(student.user.id))
      },
      onEdit: (student) => {
        editingStudentId.value = student.id
        isPersonalOpen.value = true
      },
      onDelete: async (student, { closeAlert, setLoading }) => {
        setLoading(true)
        try {
          await deleteStudent(student.id)
          toast.success('Siswa berhasil dihapus.')
          closeAlert()
        } catch (err) {
          toast.error(readServiceError(err, 'Gagal menghapus data siswa.'))
        } finally {
          setLoading(false)
        }
      },
    },
    grades.value,
  ),
)

function handleGradeChange(val: string) {
  gradeId.value = val
  classroomId.value = 'all'
  page.value = 1
}

function handleClassroomChange(val: string) {
  classroomId.value = val
  page.value = 1
}

function resetFilters() {
  gradeId.value = 'all'
  classroomId.value = 'all'
  page.value = 1
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Daftar Siswa</CardTitle>
        <ImportExportActions
          create-label="Tambah Siswa"
          :can-create="can('students.create')"
          :can-import="canImport"
          @create="router.push('/student/create')"
          @open-import-export="importExport.isImportExportOpen.value = true"
        />
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-2 pb-4"
      >
        <StudentFilterDialog
          v-if="canReadClassrooms"
          :grade-id="gradeId"
          :classroom-id="classroomId"
          :grades="grades"
          :classrooms="classrooms"
          @update:grade-id="handleGradeChange"
          @update:classroom-id="handleClassroomChange"
          @reset="resetFilters"
        />

        <DataTable
          :columns="columns"
          :data="students"
          :is-loading="isLoading"
          :total-items="totalStudents"
          :page="page"
          :page-size="pageSize"
          :sort="sort"
          item-label="siswa"
          @update:page="(p) => (page = p)"
          @update:page-size="
            (s) => {
              pageSize = s
              page = 1
            }
          "
          @update:sort="setSort"
        >
          <template #header-right>
            <SearchInput
              v-model="searchInput"
              label="Cari siswa"
            />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <ImportExportDialog
      v-if="canImport"
      v-model:open="importExport.isImportExportOpen.value"
      :is-processing="importExport.isImporting.value"
      :labels="studentImportExportLabels"
      :hide-export="!can('students.read-personal')"
      @download-template="importExport.downloadTemplate"
      @export-data="importExport.exportData"
      @import-data="importExport.handleFileUpload"
    />

    <ImportPreviewDialog
      v-model:open="importExport.isConflictDialogOpen.value"
      :rows="importExport.conflictRows.value"
      :columns="studentImportColumns"
      :loading="importExport.isResolvingConflicts.value"
      :progress="importExport.resolveProgress.value"
      @resolve="importExport.handleResolveConflicts"
    />

    <EditStudentIdentityDialog
      v-model:open="isPersonalOpen"
      :student-id="editingStudentId"
      :grades="grades"
      @reload="invalidateStudents"
    />
  </div>
</template>
