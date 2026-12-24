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
import AchievementFormDialog from '../components/AchievementFormDialog.vue'
import { createAchievementColumns } from '../components/achievementColumns'
import { useAchievements } from '../composables/useAchievements'
import type { Achievement } from '../types'

const filterId = useId()
const {
  semesterId,
  semesters,
  classrooms,
  semesterClassrooms,
  enrollments,
  fields,
  levels,
  items,
  isLoading,
  canReadSemesters,
  canReadEnrollments,
  canReadFields,
  canReadLevels,
  canCreate,
  canUpdate,
  canDelete,
  deleteAchievement,
  invalidate,
} = useAchievements()

const formOpen = ref(false)
const active = ref<Achievement | null>(null)

function periodLabel(s: Semester): string {
  return `${s.academicYear.name} ${semesterLabel(s.type.name)}`.trim()
}

function enrollmentOf(row: Achievement) {
  return enrollments.value.find((e) => e.id === row.enrollmentId)
}

function studentName(row: Achievement): string {
  return enrollmentOf(row)?.student?.user?.profile?.name ?? '-'
}

function classroomCode(row: Achievement): string {
  const cid = enrollmentOf(row)?.classroomId
  return classrooms.value.find((c) => c.id === cid)?.code ?? '-'
}

function openForm(item: Achievement | null) {
  active.value = item
  formOpen.value = true
}

const columns = computed(() =>
  createAchievementColumns({
    studentName,
    classroomCode,
    canUpdate: canUpdate.value,
    canDelete: canDelete.value,
    onEdit: openForm,
    onDelete: async (item, { closeAlert, setLoading }) => {
      setLoading(true)
      try {
        await deleteAchievement(item.id)
        toast.success('Prestasi dihapus.')
        closeAlert()
      } catch (err) {
        toast.error(readServiceError(err, 'Gagal menghapus prestasi.'))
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
        <CardTitle size="lg">Prestasi</CardTitle>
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
            Data prestasi per semester tidak dapat dimuat karena akun Anda tidak
            memiliki izin membaca daftar semester.
          </AlertDescription>
        </Alert>

        <Alert
          v-else-if="!canReadFields || !canReadLevels"
          role="status"
        >
          <AlertCircle class="size-4" />
          <AlertDescription>
            Sebagian pilihan referensi bidang atau tingkat lomba tidak tersedia
            karena keterbatasan izin baca.
          </AlertDescription>
        </Alert>

        <DataTable
          mobile="cards"
          :columns="columns"
          :data="items"
          :is-loading="isLoading"
          item-label="prestasi"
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
            v-if="canCreate && semesterId"
            #header-left
          >
            <Button @click="openForm(null)">
              <Plus class="size-4" />
              Tambah
            </Button>
          </template>
          <template #empty>
            <DataTableEmpty message="Belum ada prestasi." />
          </template>
        </DataTable>
      </CardContent>
      <CardFooter plain />
    </Card>

    <AchievementFormDialog
      v-model:open="formOpen"
      :item="active"
      :semester-id="semesterId"
      :classrooms="semesterClassrooms"
      :fields="fields"
      :levels="levels"
      :can-read-enrollments="canReadEnrollments"
      @saved="invalidate"
    />
  </div>
</template>
