<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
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
import CurriculumFormDialog from '../components/CurriculumFormDialog.vue'
import { createCurriculumColumns } from '../components/curriculumColumns'
import { useCurricula } from '../composables/useCurricula'
import type { CurriculumFormValues } from '../schemas/curriculumSchema'
import type { Curriculum } from '../types'

const ALL_ACADEMIC_YEARS = '__all__'

const router = useRouter()
const { can } = useRoleGuard()
const selectedAcademicYearId = useQueryState('academicYearId', queryString(''))

const {
  curricula,
  academicYears,
  isLoading,
  isError,
  isSaving,
  refetch,
  saveCurriculum,
  deleteCurriculum,
} = useCurricula(selectedAcademicYearId)

const isFormOpen = ref(false)
const editingItem = ref<Curriculum | null>(null)
const formError = ref<string | null>(null)

function openForm(item: Curriculum | null) {
  editingItem.value = item
  formError.value = null
  isFormOpen.value = true
}

function handleAcademicYearChange(value: AcceptableValue) {
  if (typeof value !== 'string') return
  selectedAcademicYearId.value = value === ALL_ACADEMIC_YEARS ? '' : value
}

async function handleDelete(
  curriculum: Curriculum,
  { closeAlert, setLoading }: DeleteActionCallbacks,
) {
  setLoading(true)
  if (await deleteCurriculum(curriculum.id)) closeAlert()
  setLoading(false)
}

const tableColumns = computed(() =>
  createCurriculumColumns({
    showActions:
      can('curriculum-subjects.read') ||
      can('curricula.update') ||
      can('curricula.delete'),
    canView: can('curriculum-subjects.read'),
    canUpdate: can('curricula.update'),
    canDelete: can('curricula.delete'),
    onView: (item) => {
      void router.push(`/academic/curriculum/${item.id}/subject`)
    },
    onEdit: (item) => openForm(item),
    onDelete: handleDelete,
  }),
)

async function handleSubmit(values: CurriculumFormValues) {
  formError.value = null
  try {
    await saveCurriculum(editingItem.value, values)
    isFormOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal menyimpan kurikulum.')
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
        <CardTitle size="lg">Kurikulum</CardTitle>
        <Button
          v-if="can('curricula.create')"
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
          <AlertTitle>Gagal memuat data kurikulum</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Terjadi kesalahan saat mengambil daftar kurikulum.</span>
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
          :data="curricula"
          :is-loading="isLoading"
          item-label="kurikulum"
          filter-column="name"
          filter-placeholder="Cari kurikulum..."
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
          <template #empty>
            <DataTableEmpty message="Belum ada data kurikulum terdaftar." />
          </template>
        </DataTable>

        <CurriculumFormDialog
          v-if="can('curricula.create') || can('curricula.update')"
          v-model:open="isFormOpen"
          :academic-years="academicYears"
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
