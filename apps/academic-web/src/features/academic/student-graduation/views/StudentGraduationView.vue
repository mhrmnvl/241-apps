<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  AppCombobox,
  DataTable,
  SearchInput,
  type ComboboxOption,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { watchDebounced } from '@vueuse/core'
import { toast } from 'vue-sonner'
import { extractAcademicError } from '@/shared/api/errorMessage'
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
  academicYears,
  students,
  canReadAcademicYears,
  canReadStudents,
  page,
  pageSize,
  academicYearId,
  search,
  isSaving,
  createGraduation,
  updateGraduation,
  deleteGraduation,
} = useStudentGraduations()

const isModalOpen = ref(false)
const editingItem = ref<StudentGraduation | null>(null)
const formError = ref<string | null>(null)
const searchInput = ref(search.value)

watchDebounced(
  searchInput,
  (val) => {
    search.value = val
    page.value = 1
  },
  { debounce: 300 },
)

const studentById = computed(
  () => new Map(students.value.map((s) => [s.id, s])),
)

const academicYearFilterOptions = computed<ComboboxOption[]>(() => [
  { value: '', label: 'Semua Tahun Ajaran' },
  ...academicYears.value.map((ay) => ({
    value: ay.id,
    label: `${ay.name}${ay.isActive ? ' (Aktif)' : ''}`,
  })),
])

const columns = computed(() =>
  createStudentGraduationColumns({
    resolveNis: (studentId, identifier) =>
      studentById.value.get(studentId)?.nis ?? identifier ?? '-',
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
        toast.error(
          extractAcademicError(err, 'Gagal menghapus data kelulusan.'),
        )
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
    formError.value = extractAcademicError(
      err,
      'Gagal menyimpan data kelulusan.',
    )
  }
}

function handleAcademicYearFilter(val: string | null) {
  academicYearId.value = val ?? ''
  page.value = 1
}

watch(isModalOpen, (isOpen) => {
  if (!isOpen) {
    editingItem.value = null
    formError.value = null
  }
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Alumni</CardTitle>
        <Button
          v-if="can('graduations.create')"
          variant="outline"
          @click="isModalOpen = true"
        >
          <Plus class="size-4" />
          Tambah
        </Button>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-2 pb-4"
      >
        <div
          v-if="canReadAcademicYears"
          class="max-w-xs"
        >
          <FloatingLabelField
            label="Tahun Ajaran"
            for="alumni-year-filter"
            always-float
          >
            <AppCombobox
              id="alumni-year-filter"
              :model-value="academicYearId"
              :options="academicYearFilterOptions"
              placeholder="Semua Tahun Ajaran"
              search-placeholder="Cari tahun ajaran..."
              empty-text="Tahun ajaran tidak ditemukan."
              @update:model-value="handleAcademicYearFilter"
            />
          </FloatingLabelField>
        </div>

        <DataTable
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
          <template #header-right>
            <SearchInput
              v-model="searchInput"
              label="Cari nama siswa"
            />
          </template>
        </DataTable>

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
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
