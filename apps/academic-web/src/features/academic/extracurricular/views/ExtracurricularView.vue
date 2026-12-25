<script setup lang="ts">
import { semesterLabel } from '@mts241alikhlash/web-shared/constants/labels'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { AlertCircle, Plus } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { toast } from 'vue-sonner'
import { semesterFilterOptions } from '@/features/academic/shared/filterOptions'
import ExtracurricularFormDialog from '../components/ExtracurricularFormDialog.vue'
import ExtracurricularMembersDialog from '../components/ExtracurricularMembersDialog.vue'
import { createExtracurricularColumns } from '../components/extracurricularColumns'
import { useExtracurriculars } from '../composables/useExtracurriculars'
import type { Extracurricular } from '../types'

const {
  semesterId,
  semesters,
  semesterClassrooms,
  employees,
  items,
  isLoading,
  isError,
  isFetching,
  refetch,
  canReadSemesters,
  canReadEmployees,
  canReadEnrollments,
  canManage,
  canManageMembers,
  deleteExtracurricular,
  invalidate,
} = useExtracurriculars()

const formOpen = ref(false)
const membersOpen = ref(false)
const active = ref<Extracurricular | null>(null)

function employeeName(employeeId: string | null | undefined): string {
  if (!employeeId) return '-'
  return employees.value.find((e) => e.id === employeeId)?.name ?? '-'
}

function openForm(item: Extracurricular | null) {
  active.value = item
  formOpen.value = true
}

function openMembers(item: Extracurricular) {
  active.value = item
  membersOpen.value = true
}

const semesterOptions = computed(() => semesterFilterOptions(semesters.value))

const columns = computed(() =>
  createExtracurricularColumns({
    employeeName,
    canManage: canManage.value,
    canManageMembers: canManageMembers.value,
    onOpenMembers: openMembers,
    onEdit: openForm,
    onDelete: async (item, { closeAlert, setLoading }) => {
      setLoading(true)
      try {
        await deleteExtracurricular(item.id)
        toast.success('Ekstrakurikuler dihapus.')
        closeAlert()
      } catch (err) {
        toast.error(readServiceError(err, 'Gagal menghapus ekstrakurikuler.'))
      } finally {
        setLoading(false)
      }
    },
  }),
)
</script>

<template>
  <PageCard title="Ekstrakurikuler">
    <template
      v-if="canManage"
      #actions
    >
      <Button
        class="shrink-0"
        @click="openForm(null)"
      >
        <Plus class="size-4" /> Tambah
      </Button>
    </template>
    <Alert
      v-if="!canReadSemesters"
      role="status"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>
        Daftar semester tidak dapat dimuat karena akun Anda tidak memiliki izin
        membaca data semester.
      </AlertDescription>
    </Alert>
    <ServiceUnavailable
      v-if="isError"
      subject="Data ekstrakurikuler"
      message="Terjadi kesalahan saat mengambil daftar ekstrakurikuler."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />
    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="items"
      :is-loading="isLoading"
      item-label="ekstrakurikuler"
      hide-pagination
    >
      <template
        v-if="canReadSemesters"
        #filters
      >
        <SelectFilter
          v-model="semesterId"
          label="Semester"
          placeholder="Pilih semester"
          :options="semesterOptions"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada ekstrakurikuler." />
      </template>
    </DataTable>
    <template #dialogs>
      <ExtracurricularFormDialog
        v-model:open="formOpen"
        :item="active"
        :employees="employees"
        :can-read-employees="canReadEmployees"
        @saved="invalidate"
      />
      <ExtracurricularMembersDialog
        v-model:open="membersOpen"
        :item="active"
        :semester-id="semesterId"
        :classrooms="semesterClassrooms"
        :can-read-enrollments="canReadEnrollments"
        @saved="invalidate"
      />
    </template>
  </PageCard>
</template>
