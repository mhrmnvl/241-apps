<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { BackButton } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
  { title: 'Kelas', href: '/academic/classroom' },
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
    infoFormError.value = readServiceError(
      error,
      'Gagal memperbarui kelas.',
    )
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
  <div class="space-y-4 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke daftar kelas"
            @click="void router.push('/academic/classroom')"
          />
          <CardTitle size="lg">
            Kelola Kelas {{ state.currentClassroom.value?.displayName ?? '' }}
          </CardTitle>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-4"
      >
        <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
          <ClassroomInfoCard
            :current-classroom="state.currentClassroom.value"
            :active-semester="state.activeSemester.value"
            :can-edit="can('classrooms.update')"
            @manage="isEditInfoOpen = true"
          />

          <ClassroomStructureCard
            :classroom-supervisor-label="state.classroomSupervisorLabel.value"
            :classroom-structure="state.classroomStructure.value"
            :can-manage="can('classrooms.create') || can('classrooms.update')"
            @manage="isStructureOpen = true"
          />
        </div>

        <ClassroomStudentsCard
          ref="studentsCardRef"
          :classroom-enrollments="state.classroomEnrollments.value"
          :capacity="state.currentClassroom.value?.capacity ?? 0"
          :manage-loading="state.loadingEnrollments.value"
          :can-read="state.canReadEnrollments.value"
          :can-create="can('enrollments.create')"
          :can-update="can('enrollments.update')"
          :can-delete="can('enrollments.delete')"
          @add-student="void openAddStudentDialog()"
          @transfer-students="handleTransferStudents"
          @unenroll-students="void handleUnenrollStudents($event)"
        />
      </CardContent>
    </Card>

    <AddStudentDialog
      v-if="can('enrollments.create')"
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
      v-if="can('enrollments.update')"
      v-model:open="isTransferOpen"
      :enrollments="transferEnrollments"
      :current-classroom-id="classroomId"
      :classrooms="state.classrooms.value"
      :loading="state.transferring.value"
      @transfer="handleTransfer"
    />

    <ClassroomStructureDialog
      v-if="can('classrooms.create') || can('classrooms.update')"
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
  </div>
</template>
