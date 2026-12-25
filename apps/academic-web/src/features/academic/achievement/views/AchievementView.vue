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
import AchievementFormDialog from '../components/AchievementFormDialog.vue'
import { createAchievementColumns } from '../components/achievementColumns'
import { useAchievements } from '../composables/useAchievements'
import type { Achievement } from '../types'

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
  isError,
  isFetching,
  refetch,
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

const semesterOptions = computed(() => semesterFilterOptions(semesters.value))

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
  <PageCard title="Prestasi">
    <template
      v-if="canCreate && semesterId"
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
    <ServiceUnavailable
      v-if="isError"
      subject="Data prestasi"
      message="Terjadi kesalahan saat mengambil daftar prestasi."
      :retry="() => void refetch()"
      :is-retrying="isFetching"
    />
    <DataTable
      v-else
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
        <SelectFilter
          v-model="semesterId"
          label="Semester"
          placeholder="Pilih semester"
          :options="semesterOptions"
        />
      </template>
      <template #empty>
        <DataTableEmpty message="Belum ada prestasi." />
      </template>
    </DataTable>
    <template #dialogs>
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
    </template>
  </PageCard>
</template>
