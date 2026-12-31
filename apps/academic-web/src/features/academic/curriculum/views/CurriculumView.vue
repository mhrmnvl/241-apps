<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { academicYearFilterOptions } from '@/features/academic/shared/filterOptions'
import CurriculumFormDialog from '../components/CurriculumFormDialog.vue'
import { createCurriculumColumns } from '../components/curriculumColumns'
import { useCurricula } from '../composables/useCurricula'
import type { CurriculumFormValues } from '../schemas/curriculumSchema'
import type { Curriculum } from '../types'

const router = useRouter()
const { can } = useRoleGuard()
const selectedAcademicYearId = useQueryState('academicYearId', queryString(''))

const {
  curricula,
  academicYears,
  isLoading,
  isError,
  isFetching,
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

async function handleDelete(
  curriculum: Curriculum,
  { closeAlert, setLoading, setError }: DeleteActionCallbacks,
) {
  setLoading(true)
  if (await deleteCurriculum(curriculum.id, setError)) closeAlert()
  setLoading(false)
}

const academicYearOptions = computed(() =>
  academicYearFilterOptions(academicYears.value),
)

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
  <PageCard title="Kurikulum">
    <template
      v-if="can('curricula.create')"
      #actions
    >
      <Button
        type="button"
        class="shrink-0"
        @click="openForm(null)"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Data kurikulum"
      message="Terjadi kesalahan saat mengambil daftar kurikulum."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />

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
        <SelectFilter
          :model-value="
            academicYears.some(
              (year) => year.isActive && year.id === selectedAcademicYearId,
            )
              ? ''
              : selectedAcademicYearId
          "
          label="Tahun Ajaran"
          :options="academicYearOptions"
          @update:model-value="selectedAcademicYearId = $event"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada data kurikulum terdaftar." />
      </template>
    </DataTable>

    <template #dialogs>
      <CurriculumFormDialog
        v-if="can('curricula.create') || can('curricula.update')"
        v-model:open="isFormOpen"
        :academic-years="academicYears"
        :edit-data="editingItem"
        :submitting="isSaving"
        :error-message="formError"
        @submit="handleSubmit"
      />
    </template>
  </PageCard>
</template>
