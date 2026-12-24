<script setup lang="ts">
import { semesterLabel } from '@mts241alikhlash/web-shared/constants/labels'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, useId } from 'vue'
import { AlertCircle, Plus } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { toast } from 'vue-sonner'
import type { Semester } from '@/features/academic/semester'
import ExtracurricularFormDialog from '../components/ExtracurricularFormDialog.vue'
import ExtracurricularMembersDialog from '../components/ExtracurricularMembersDialog.vue'
import { createExtracurricularColumns } from '../components/extracurricularColumns'
import { useExtracurriculars } from '../composables/useExtracurriculars'
import type { Extracurricular } from '../types'

const filterId = useId()
const {
  semesterId,
  semesters,
  semesterClassrooms,
  employees,
  items,
  isLoading,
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

function periodLabel(s: Semester): string {
  return `${s.academicYear.name} ${semesterLabel(s.type.name)}`.trim()
}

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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Ekstrakurikuler</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col gap-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="!canReadSemesters"
          role="status"
        >
          <AlertCircle class="size-4" />
          <AlertDescription>
            Daftar semester tidak dapat dimuat karena akun Anda tidak memiliki
            izin membaca data semester.
          </AlertDescription>
        </Alert>

        <DataTable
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
            <FloatingLabelField
              label="Semester"
              :for="`${filterId}-semester`"
              class="w-fit min-w-44"
              always-float
            >
              <Select v-model="semesterId">
                <SelectTrigger
                  :id="`${filterId}-semester`"
                  class="w-full"
                >
                  <SelectValue
                    :placeholder="
                      semesters.length
                        ? 'Belum ada semester aktif'
                        : 'Pilih semester'
                    "
                  />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem
                    v-for="s in semesters"
                    :key="s.id"
                    :value="s.id"
                  >
                    {{ periodLabel(s) }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </FloatingLabelField>
          </template>
          <template
            v-if="canManage"
            #header-left
          >
            <Button @click="openForm(null)">
              <Plus class="size-4" />
              Tambah
            </Button>
          </template>
          <template #empty>
            <DataTableEmpty message="Belum ada ekstrakurikuler." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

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
  </div>
</template>
