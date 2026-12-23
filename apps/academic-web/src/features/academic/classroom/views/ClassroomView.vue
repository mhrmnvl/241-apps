<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import {
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import ClassroomFormDialog from '../components/ClassroomFormDialog.vue'
import { createClassroomColumns } from '../components/classroomColumns'
import { useClassrooms } from '../composables/useClassrooms'
import type { ClassroomFormValues } from '../schemas/classroomSchemas'
import type { Classroom } from '../types'

const ALL_ACADEMIC_YEARS = '__all__'

const router = useRouter()
const { can } = useRoleGuard()
const selectedAcademicYearId = useQueryState('academicYearId', queryString(''))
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
  classrooms,
  academicYears,
  grades,
  activeSemesterId,
  isLoading,
  isError,
  isSaving,
  refetch,
  saveClassroom,
  deleteClassroom,
} = useClassrooms(selectedAcademicYearId, debouncedSearch)

const isFormOpen = ref(false)
const formError = ref<string | null>(null)

function handleAcademicYearChange(value: AcceptableValue) {
  if (typeof value !== 'string') return
  selectedAcademicYearId.value = value === ALL_ACADEMIC_YEARS ? '' : value
}

async function handleDelete(
  classroom: Classroom,
  { closeAlert, setLoading }: DeleteActionCallbacks,
) {
  setLoading(true)
  if (await deleteClassroom(classroom.id)) closeAlert()
  setLoading(false)
}

const tableColumns = computed(() =>
  createClassroomColumns({
    activeSemesterId: activeSemesterId.value,
    showActions: true,
    canDelete: can('classrooms.delete'),
    onManage: (item) => {
      void router.push({ name: 'classroom-manage', params: { id: item.id } })
    },
    onDelete: handleDelete,
  }),
)

async function handleSubmit(values: ClassroomFormValues) {
  formError.value = null
  try {
    await saveClassroom(null, values)
    isFormOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal menyimpan kelas.')
  }
}

watch(isFormOpen, (open) => {
  if (!open) formError.value = null
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col p-4 sm:p-6">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Kelas</CardTitle>
        <Button
          v-if="can('classrooms.create')"
          type="button"
          @click="isFormOpen = true"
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
          <AlertTitle>Gagal memuat daftar kelas</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar kelas.</span>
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
          :data="classrooms"
          :is-loading="isLoading"
          item-label="kelas"
        >
          <template #filters>
            <Select
              :model-value="selectedAcademicYearId || ALL_ACADEMIC_YEARS"
              @update:model-value="handleAcademicYearChange"
            >
              <SelectTrigger class="w-[170px]">
                <SelectValue placeholder="Tahun Ajaran" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem :value="ALL_ACADEMIC_YEARS">
                  Semua Tahun Ajaran
                </SelectItem>
                <SelectItem
                  v-for="year in academicYears"
                  :key="year.id"
                  :value="year.id"
                >
                  {{ year.name }}
                </SelectItem>
              </SelectContent>
            </Select>
          </template>
          <template #header-right>
            <SearchInput
              v-model="searchKeyword"
              label="Cari kelas"
            />
          </template>
          <template #empty>
            <DataTableEmpty message="Belum ada data kelas terdaftar." />
          </template>
        </DataTable>

        <ClassroomFormDialog
          v-if="can('classrooms.create')"
          v-model:open="isFormOpen"
          :academic-years="academicYears"
          :grades="grades"
          :submitting="isSaving"
          :error-message="formError"
          @submit="handleSubmit"
        />
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
