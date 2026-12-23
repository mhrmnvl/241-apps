<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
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
import StudentFilterDialog from '../components/StudentFilterDialog.vue'
import { createStudentAccountColumns } from '../components/studentAccountColumns'
import { useStudents } from '../composables/useStudents'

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
  toggleActive,
} = useStudents()

const searchInput = ref(search.value)

watchDebounced(
  searchInput,
  (val) => {
    search.value = val
    page.value = 1
  },
  { debounce: 300 },
)

const columns = computed(() =>
  createStudentAccountColumns(
    {
      canUpdate: can('students.update'),
      canDelete: can('students.delete'),
      onToggleActive: async (student, isActive) => {
        try {
          await toggleActive({ id: student.id, isActive })
          toast.success(
            `Status akun berhasil diubah menjadi ${isActive ? 'Aktif' : 'Nonaktif'}.`,
          )
        } catch (err) {
          toast.error(
            readServiceError(err, 'Gagal mengubah status akun siswa.'),
          )
        }
      },
      onDelete: async (student, { closeAlert, setLoading }) => {
        setLoading(true)
        try {
          await deleteStudent(student.id)
          toast.success('Akun siswa berhasil dihapus.')
          closeAlert()
        } catch (err) {
          toast.error(readServiceError(err, 'Gagal menghapus akun siswa.'))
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
        <CardTitle size="lg">Akun Siswa</CardTitle>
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
          title="Filter Akun Siswa"
          description="Saring daftar akun siswa berdasarkan tingkat dan kelas."
          use-display-name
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
          item-label="akun siswa"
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
  </div>
</template>
