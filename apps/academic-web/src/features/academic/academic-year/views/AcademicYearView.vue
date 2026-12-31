<script setup lang="ts">
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { useQuery } from '@tanstack/vue-query'
import { semesterApi, SEMESTERS_QUERY_KEY } from '@/features/academic/semester'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  FormDialog,
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import AcademicYearFormDialog from '../components/AcademicYearFormDialog.vue'
import { createAcademicYearColumns } from '../components/academicYearColumns'
import { useAcademicYears } from '../composables/useAcademicYears'
import type { AcademicYearFormValues } from '../schemas/academicYearSchema'
import type { AcademicYear } from '../types'

const { can } = useRoleGuard()
const {
  academicYears,
  isLoading,
  isError,
  isFetching,
  isSaving,
  isToggling,
  refetch,
  saveAcademicYear,
  deleteAcademicYear,
  activateAcademicYear,
} = useAcademicYears()
const isFormOpen = ref(false)
const editingItem = ref<AcademicYear | null>(null)
const formError = ref<string | null>(null)
const target = ref<AcademicYear | null>(null)
const previous = ref<AcademicYear | null>(null)
const semesterId = ref('')
const activationError = ref('')
const periods = useQuery({
  queryKey: SEMESTERS_QUERY_KEY,
  queryFn: () => semesterApi.list(),
  enabled: computed(() => Boolean(target.value) && can('semesters.read')),
})
const choices = computed(
  () =>
    periods.data.value?.filter((s) => s.academicYearId === target.value?.id) ??
    [],
)
const canActivate = computed(
  () =>
    can('semesters.read') &&
    !periods.isFetching.value &&
    !periods.isError.value &&
    choices.value.some((s) => s.id === semesterId.value),
)

function openEdit(academicYear: AcademicYear | null) {
  editingItem.value = academicYear
  formError.value = null
  isFormOpen.value = true
}

async function handleDelete(
  academicYear: AcademicYear,
  { closeAlert, setLoading }: DeleteActionCallbacks,
) {
  setLoading(true)
  if (await deleteAcademicYear(academicYear.id)) closeAlert()
  setLoading(false)
}

const tableColumns = computed(() =>
  createAcademicYearColumns({
    showActions: can('academic-years.update') || can('academic-years.delete'),
    canUpdate: can('academic-years.update'),
    canDelete: can('academic-years.delete'),
    onEdit: openEdit,
    onDelete: handleDelete,
    onActivate: (item) => {
      previous.value = findActive(academicYears.value)
      target.value = item
      semesterId.value = ''
      activationError.value = ''
    },
  }),
)

async function handleSubmit(values: AcademicYearFormValues) {
  formError.value = null
  try {
    await saveAcademicYear(editingItem.value, values)
    isFormOpen.value = false
  } catch (error: unknown) {
    formError.value = readServiceError(error, 'Gagal menyimpan tahun ajaran.')
  }
}

async function handleConfirmAction() {
  if (!target.value || !canActivate.value || isToggling.value) return
  try {
    await activateAcademicYear(
      target.value.id,
      semesterId.value,
      previous.value?.id ?? null,
    )
    target.value = null
  } catch (error) {
    activationError.value = readServiceError(
      error,
      'Gagal mengaktifkan tahun ajaran.',
    )
  }
}
</script>

<template>
  <PageCard title="Tahun Ajaran">
    <template
      v-if="can('academic-years.create')"
      #actions
    >
      <Button
        type="button"
        @click="openEdit(null)"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>
    <ServiceUnavailable
      v-if="isError"
      subject="Data tahun ajaran"
      message="Terjadi kesalahan saat mengambil daftar tahun ajaran."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />
    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="academicYears"
      :is-loading="isLoading"
      item-label="tahun ajaran"
      filter-column="name"
      filter-placeholder="Cari tahun ajaran..."
    >
      <template #empty>
        <DataTableEmpty message="Belum ada data tahun ajaran terdaftar." />
      </template>
    </DataTable>

    <template #dialogs>
      <AcademicYearFormDialog
        v-if="can('academic-years.create') || can('academic-years.update')"
        v-model:open="isFormOpen"
        :edit-data="editingItem"
        :submitting="isSaving"
        :error-message="formError"
        @submit="handleSubmit"
      />

      <FormDialog
        v-if="target"
        open
        :title="'Aktifkan tahun ajaran ' + target.name + '?'"
        :description="
          previous
            ? `Tahun ajaran ${previous.name} dan semester aktifnya akan dinonaktifkan.`
            : 'Pilih semester yang akan diaktifkan.'
        "
        submit-label="Aktifkan"
        :submitting="isToggling"
        :submit-disabled="!canActivate"
        :error-message="activationError"
        @update:open="target = null"
        @submit="handleConfirmAction"
      >
        <p v-if="!can('semesters.read')">
          Anda tidak dapat melihat daftar semester.
        </p>
        <ServiceUnavailable
          v-else-if="periods.isError.value"
          subject="Semester"
          message="Gagal memuat semester."
          :retry="() => void periods.refetch()"
        />
        <p v-else-if="periods.isFetching.value">Memuat semester…</p>
        <p v-else-if="!choices.length">
          Buat semester dulu di halaman Semester.
        </p>
        <fieldset
          v-else
          class="space-y-2"
          :disabled="isToggling"
        >
          <legend>Pilih semester</legend>
          <label
            v-for="period in choices"
            :key="period.id"
            class="flex items-center gap-2"
          >
            <input
              v-model="semesterId"
              type="radio"
              name="semester"
              :value="period.id"
            />
            {{ period.type.name }}
          </label>
        </fieldset>
      </FormDialog>
    </template>
  </PageCard>
</template>
