<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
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
import { toast } from 'vue-sonner'
import { academicYearFilterOptions } from '@/features/academic/shared/filterOptions'
import StudentGraduationFormDialog from '../components/StudentGraduationFormDialog.vue'
import { createStudentGraduationColumns } from '../components/studentGraduationColumns'
import { useStudentGraduations } from '../composables/useStudentGraduations'
import type {
  CreateStudentGraduationPayload,
  StudentGraduation,
} from '../types'

const { can } = useRoleGuard()
const {
  items,
  totalItems,
  isLoading,
  isError,
  isFetching,
  refetch,
  academicYears,
  students,
  canReadAcademicYears,
  canReadStudents,
  page,
  pageSize,
  academicYearId,
  searchInput,
  handleAcademicYearFilter,
  isSaving,
  createGraduation,
  updateGraduation,
  deleteGraduation,
} = useStudentGraduations()

const isModalOpen = ref(false)
const editingItem = ref<StudentGraduation | null>(null)
const formError = ref<string | null>(null)
const studentById = computed(
  () => new Map(students.value.map((s) => [s.id, s])),
)

const academicYearOptions = computed(() =>
  academicYearFilterOptions(academicYears.value, 'all'),
)

const columns = computed(() =>
  createStudentGraduationColumns({
    resolveNis: (studentId, username) =>
      studentById.value.get(studentId)?.nis ?? username ?? '-',
    resolveNisn: (studentId) => studentById.value.get(studentId)?.nisn ?? '-',
    canUpdate: can('graduations.update'),
    canDelete: can('graduations.delete'),
    onEdit: (item) => {
      editingItem.value = item
      isModalOpen.value = true
    },
    onDelete: async (item, { closeAlert, setLoading }) => {
      setLoading(true)
      try {
        await deleteGraduation(item.id)
        toast.success('Data kelulusan berhasil dihapus.')
        closeAlert()
      } catch (err) {
        toast.error(readServiceError(err, 'Gagal menghapus data kelulusan.'))
      } finally {
        setLoading(false)
      }
    },
  }),
)

async function handleSave(payload: CreateStudentGraduationPayload) {
  formError.value = null
  try {
    if (editingItem.value) {
      await updateGraduation({
        id: editingItem.value.id,
        payload: {
          academicYearId: payload.academicYearId,
          graduationDate: payload.graduationDate,
          certificateNo: payload.certificateNo,
          note: payload.note,
        },
      })
      toast.success('Data kelulusan berhasil diperbarui.')
    } else {
      await createGraduation(payload)
      toast.success('Data kelulusan berhasil ditambahkan.')
    }
    isModalOpen.value = false
  } catch (err) {
    formError.value = readServiceError(err, 'Gagal menyimpan data kelulusan.')
  }
}

watch(isModalOpen, (isOpen) => {
  if (!isOpen) {
    editingItem.value = null
    formError.value = null
  }
})
</script>

<template>
  <PageCard title="Alumni">
    <template
      v-if="can('graduations.create')"
      #actions
    >
      <Button
        class="shrink-0"
        @click="isModalOpen = true"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Data alumni"
      message="Terjadi kesalahan saat mengambil daftar alumni."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="items"
      :is-loading="isLoading"
      :total-items="totalItems"
      :page="page"
      :page-size="pageSize"
      item-label="alumni"
      @update:page="(p) => (page = p)"
      @update:page-size="
        (s) => {
          pageSize = s
          page = 1
        }
      "
    >
      <template
        v-if="canReadAcademicYears"
        #filters
      >
        <SelectFilter
          :model-value="academicYearId"
          label="Tahun Ajaran"
          :options="academicYearOptions"
          @update:model-value="handleAcademicYearFilter"
        />
      </template>
      <template #search>
        <SearchInput
          v-model="searchInput"
          label="Cari nama siswa"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada data alumni yang sesuai." />
      </template>
    </DataTable>

    <template #dialogs>
      <StudentGraduationFormDialog
        v-if="isModalOpen"
        v-model:open="isModalOpen"
        :edit-data="editingItem"
        :form-error="formError"
        :is-saving="isSaving"
        :students="students"
        :academic-years="academicYears"
        :can-read-students="canReadStudents"
        :can-read-academic-years="canReadAcademicYears"
        @save="handleSave"
      />
    </template>
  </PageCard>
</template>
