<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { AlertCircle, Filter } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import AttendanceConfirmDialog from '../components/AttendanceConfirmDialog.vue'
import AttendanceDateToolbar from '../components/AttendanceDateToolbar.vue'
import AttendanceDrillTable from '../components/AttendanceDrillTable.vue'
import AttendanceInputFilterDialog from '../components/AttendanceInputFilterDialog.vue'
import AttendanceInputFooter from '../components/AttendanceInputFooter.vue'
import AttendanceInputTable from '../components/AttendanceInputTable.vue'
import { useAttendanceDrill } from '../composables/useAttendanceDrill'
import { useAttendanceInput } from '../composables/useAttendanceInput'
import { summarizeAttendance } from '../constants/attendanceStatus'

const { can } = useRoleGuard()
const canRecordAttendance = computed(() => can('attendances.manage'))
const filterOpen = ref(false)
const confirmOpen = ref(false)
const activeClassroomRef = ref<string | null>(null)

const input = useAttendanceInput(activeClassroomRef)
const drill = useAttendanceDrill({
  semesters: input.semesters,
  classrooms: input.classrooms,
  selectedSemesterId: input.selectedSemesterId,
  canStudents: input.canStudents,
})

watch(
  drill.activeClassroomId,
  (id) => {
    activeClassroomRef.value = id
  },
  { immediate: true },
)

const undecidedCount = computed(
  () => input.inputRows.value.filter((row) => row.needsDecision).length,
)
const attendanceSummary = computed(() =>
  summarizeAttendance(input.inputRows.value),
)
const drillEmptyMessage = computed(() =>
  drill.level.value === 'classroom'
    ? 'Tidak ada kelas pada tingkat ini.'
    : input.selectedSemesterId.value
      ? 'Tidak ada kelas pada semester ini.'
      : 'Pilih tahun ajaran dan semester terlebih dahulu.',
)

function handleSaveClick() {
  if (undecidedCount.value > 0) confirmOpen.value = true
  else void input.bulkSaveAttendance()
}
async function confirmSave() {
  confirmOpen.value = false
  await input.bulkSaveAttendance()
}
</script>

<template>
  <PageCard
    :title="canRecordAttendance ? drill.pageTitle.value : 'Input Presensi'"
    :back-label="
      canRecordAttendance && drill.level.value !== 'grade'
        ? drill.backLabel.value
        : undefined
    "
    @back="drill.goBack"
  >
    <Empty v-if="!canRecordAttendance">
      <EmptyHeader>
        <EmptyTitle>Akses ditolak</EmptyTitle>
        <EmptyDescription>
          Anda tidak memiliki izin untuk menginput kehadiran.
        </EmptyDescription>
      </EmptyHeader>
    </Empty>

    <Alert
      v-else-if="input.missingPermissions.value.length > 0"
      variant="destructive"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>
        Izin referensi belum lengkap untuk memuat input presensi:
        {{ input.missingPermissions.value.join(', ') }}.
      </AlertDescription>
    </Alert>

    <template v-else>
      <Alert
        v-if="input.formError.value"
        variant="destructive"
      >
        <AlertCircle class="size-4" />
        <AlertDescription>{{ input.formError.value }}</AlertDescription>
      </Alert>

      <ServiceUnavailable
        v-if="input.failure.isLoadingError.value"
        subject="Kehadiran"
        message="Terjadi kesalahan saat mengambil data kehadiran."
        :retry="input.failure.refetch"
        :is-retrying="input.failure.isFetching.value"
      />

      <AttendanceDrillTable
        v-else-if="drill.level.value !== 'student'"
        v-model:semester-id="input.selectedSemesterId.value"
        :level="drill.level.value"
        :grade-rows="drill.gradeRows.value"
        :classroom-rows="drill.classroomRows.value"
        :student-counts="drill.studentCounts.value"
        :semesters="input.semesters.value"
        :loading="input.lookupsLoading.value"
        :empty-message="drillEmptyMessage"
        @open-grade="(id) => drill.pushDrill({ grade: id })"
        @open-classroom="
          (id) =>
            drill.activeGradeId.value &&
            drill.pushDrill({
              grade: drill.activeGradeId.value,
              classroom: id,
            })
        "
        @open-filter="filterOpen = true"
      />

      <AttendanceInputTable
        v-else
        v-model:rows="input.inputRows.value"
        :loading="input.lookupsLoading.value || input.loading.value"
        :empty-message="
          !input.selectedDate.value
            ? 'Pilih tanggal terlebih dahulu.'
            : 'Belum ada data siswa pada kelas ini.'
        "
      >
        <template #filters>
          <AttendanceDateToolbar
            v-model="input.selectedDate.value"
            @shift="input.shiftDate"
          />
        </template>
        <template #mobile-filter>
          <Button
            variant="outline"
            class="shrink-0"
            @click="filterOpen = true"
          >
            <Filter class="size-4" />
            Tanggal
          </Button>
        </template>
      </AttendanceInputTable>
    </template>

    <template
      v-if="
        canRecordAttendance &&
        drill.level.value === 'student' &&
        input.isFilterReady.value &&
        input.inputRows.value.length > 0
      "
      #footer
    >
      <AttendanceInputFooter
        :undecided-count="undecidedCount"
        :is-saving="input.isSaving.value"
        :loading="input.loading.value"
        @save="handleSaveClick"
      />
    </template>

    <template #dialogs>
      <AttendanceInputFilterDialog
        v-model:open="filterOpen"
        v-model:semester-id="input.selectedSemesterId.value"
        v-model:selected-date="input.selectedDate.value"
        :level="drill.level.value"
        :semesters="input.semesters.value"
        @shift-date="input.shiftDate"
      />
      <AttendanceConfirmDialog
        v-model:open="confirmOpen"
        :summary="attendanceSummary"
        :undecided-count="undecidedCount"
        @confirm="confirmSave"
      />
    </template>
  </PageCard>
</template>
