<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { watchDebounced } from '@vueuse/core'
import { toast } from 'vue-sonner'
import StudentFilters from '../components/StudentFilters.vue'
import { createStudentAccountColumns } from '../components/studentAccountColumns'
import { useStudents } from '../composables/useStudents'

const { can } = useRoleGuard()
const {
  students,
  totalStudents,
  isLoading,
  isError,
  isFetching,
  refetch,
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
</script>

<template>
  <PageCard title="Akun Siswa">
    <ServiceUnavailable
      v-if="isError"
      subject="Data akun siswa"
      message="Terjadi kesalahan saat mengambil daftar akun siswa."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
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
      <template
        v-if="canReadClassrooms"
        #filters
      >
        <StudentFilters
          :grade-id="gradeId"
          :classroom-id="classroomId"
          :grades="grades"
          :classrooms="classrooms"
          @update:grade-id="handleGradeChange"
          @update:classroom-id="handleClassroomChange"
        />
      </template>
      <template #header-right>
        <SearchInput
          v-model="searchInput"
          label="Cari siswa"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada akun siswa yang sesuai." />
      </template>
    </DataTable>
  </PageCard>
</template>
