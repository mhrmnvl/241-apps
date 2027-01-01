<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import AddStudentDialog from '../components/AddStudentDialog.vue'
import ClassroomFormDialog from '../components/ClassroomFormDialog.vue'
import ClassroomInfoCard from '../components/ClassroomInfoCard.vue'
import ClassroomStructureCard from '../components/ClassroomStructureCard.vue'
import ClassroomStructureDialog from '../components/ClassroomStructureDialog.vue'
import ClassroomStudentsCard from '../components/ClassroomStudentsCard.vue'
import TransferStudentDialog from '../components/TransferStudentDialog.vue'
import { useClassroomManage } from '../composables/useClassroomManage'
import type { ClassroomFormValues } from '../schemas/classroomSchemas'
import type { ClassroomEnrollment, StructureFormValues } from '../types'

const route = useRoute()
const router = useRouter()
const { can } = useRoleGuard()
const classroomId = computed(() =>
  typeof route.params.id === 'string' ? route.params.id : '',
)

const state = useClassroomManage(classroomId)
const otherYear = computed(
  () => state.currentClassroom.value?.academicYear.isActive === false,
)
const list = computed(() =>
  otherYear.value
    ? '/academic/classroom?academicYearId=' +
      state.currentClassroom.value?.academicYearId
    : '/academic/classroom',
)
const canManage = computed(
  () =>
    state.rolesReady.value &&
    (can('classrooms.create') || can('classrooms.update')),
)
const canAdd = computed(() => state.canPlace.value && can('enrollments.create'))
const canTransfer = computed(
  () => state.canPlace.value && can('enrollments.update'),
)

const isAddStudentOpen = ref(false)
const isTransferOpen = ref(false)
const isStructureOpen = ref(false)
const isEditInfoOpen = ref(false)
const infoFormError = ref<string | null>(null)
const transferEnrollments = ref<ClassroomEnrollment[]>([])
const studentsCardRef = ref<{ resetSelection: () => void } | null>(null)

const remainingCapacity = computed(
  () =>
    (state.currentClassroom.value?.capacity ?? 0) -
    state.classroomEnrollments.value.length,
)

useBreadcrumbs(() => [
  { title: 'Akademik', href: '#' },
  { title: 'Kelas', href: list.value },
  { title: state.currentClassroom.value?.displayName ?? 'Kelola' },
])

async function handleSaveStructure(values: StructureFormValues) {
  if (await state.saveStructure(values)) {
    isStructureOpen.value = false
  }
}

async function handleSaveInfo(values: ClassroomFormValues) {
  infoFormError.value = null
  try {
    await state.updateClassroomInfo(values)
    isEditInfoOpen.value = false
  } catch (error: unknown) {
    infoFormError.value = readServiceError(error, 'Gagal memperbarui kelas.')
  }
}

async function openAddStudentDialog() {
  isAddStudentOpen.value = true
  await state.loadAvailableStudents()
}

async function handleEnroll(studentIds: string[]) {
  if (await state.bulkEnroll(studentIds)) {
    isAddStudentOpen.value = false
  }
}

function handleTransferStudents(enrollments: ClassroomEnrollment[]) {
  transferEnrollments.value = enrollments
  isTransferOpen.value = true
}

async function handleUnenrollStudents(enrollments: ClassroomEnrollment[]) {
  const ok = await state.unenroll(enrollments.map((item) => item.id))
  if (ok) studentsCardRef.value?.resetSelection()
}

async function handleTransfer(targetClassroomId: string, note?: string) {
  const ids = transferEnrollments.value.map((item) => item.id)
  if (await state.transfer(ids, targetClassroomId, note)) {
    isTransferOpen.value = false
    studentsCardRef.value?.resetSelection()
  }
}

watch(isEditInfoOpen, (open) => {
  if (!open) infoFormError.value = null
})
</script>

<template>
  <PageCard
    :title="`Kelola Kelas ${state.currentClassroom.value?.displayName ?? ''}`"
    back-label="Kembali ke daftar kelas"
    @back="void router.push(list)"
  >
    <ServiceUnavailable
      v-if="state.classroomQuery.isError.value"
      subject="Data kelas"
      message="Terjadi kesalahan saat mengambil data kelas."
      :retry="() => void state.classroomQuery.refetch()"
      :is-retrying="state.classroomQuery.isFetching.value"
    />

    <ServiceUnavailable
      v-else-if="state.semestersQuery.isError.value"
      subject="Semester"
      message="Daftar semester belum bisa dimuat."
      :retry="() => void state.semestersQuery.refetch()"
    />
    <template v-else>
      <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <ClassroomInfoCard
          :current-classroom="state.currentClassroom.value"
          :semester="state.semester.value"
          :can-edit="can('classrooms.update')"
          @manage="isEditInfoOpen = true"
        />

        <ClassroomStructureCard
          :classroom-supervisor-label="state.classroomSupervisorLabel.value"
          :classroom-structure="state.classroomStructure.value"
          :can-manage="canManage"
          @manage="isStructureOpen = true"
        />
      </div>

      <p
        v-if="state.missingSemester.value"
        role="status"
      >
        Semester tahun ajaran ini belum dibuat.
      </p>
      <p
        v-if="otherYear"
        role="status"
      >
        Siswa tahun ajaran ini ditempatkan lewat
        <RouterLink
          v-if="can('semesters.create')"
          class="underline"
          to="/academic/semester/promotion"
          >Kenaikan Kelas</RouterLink
        ><span v-else>Kenaikan Kelas</span>.
      </p>
      <ClassroomStudentsCard
        :key="state.semester.value?.id"
        ref="studentsCardRef"
        :classroom-enrollments="state.classroomEnrollments.value"
        :capacity="state.currentClassroom.value?.capacity ?? 0"
        :manage-loading="state.loadingEnrollments.value"
        :can-read="state.canReadEnrollments.value"
        :can-create="canAdd"
        :can-update="canTransfer"
        :can-delete="state.canPlace.value && can('enrollments.delete')"
        @add-student="void openAddStudentDialog()"
        @transfer-students="handleTransferStudents"
        @unenroll-students="void handleUnenrollStudents($event)"
      />
    </template>

    <template #dialogs>
      <AddStudentDialog
        v-if="canAdd"
        v-model:open="isAddStudentOpen"
        :class-name="state.currentClassroom.value?.displayName ?? ''"
        :students="state.availableStudents.value"
        :can-read-students="state.canReadStudents.value"
        :loading="state.loadingAvailable.value"
        :enrolling="state.enrolling.value"
        :remaining-capacity="remainingCapacity"
        @enroll="void handleEnroll($event)"
      />

      <TransferStudentDialog
        v-if="canTransfer"
        v-model:open="isTransferOpen"
        :enrollments="transferEnrollments"
        :current-classroom-id="classroomId"
        :classrooms="state.classrooms.value"
        :loading="state.transferring.value"
        @transfer="handleTransfer"
      />

      <ClassroomStructureDialog
        v-if="canManage"
        v-model:open="isStructureOpen"
        :employees="state.employees.value"
        :can-read-employees="state.canReadEmployees.value"
        :current-supervisor-label="state.classroomSupervisorLabel.value"
        :enrollments="state.classroomEnrollments.value"
        :classroom-structure="state.classroomStructure.value"
        :current-employee-id="state.currentAssignment.value?.employeeId ?? null"
        :is-saving="state.isSavingStructure.value"
        @save="void handleSaveStructure($event)"
      />

      <ClassroomFormDialog
        v-if="can('classrooms.update')"
        v-model:open="isEditInfoOpen"
        :academic-years="state.academicYears.value"
        :grades="state.grades.value"
        :edit-data="state.currentClassroom.value"
        :submitting="state.isSavingInfo.value"
        :error-message="infoFormError"
        @submit="handleSaveInfo"
      />
    </template>
  </PageCard>
</template>
