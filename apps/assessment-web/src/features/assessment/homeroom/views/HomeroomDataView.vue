<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ChevronLeft, ChevronRight } from '@lucide/vue'
import { AppCombobox, BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { ClassroomScopeFilterDialog } from '@/features/lookup/classroom'
import { useHomeroomData } from '../composables/useHomeroomData'
import HomeroomStudentForm from '../components/HomeroomStudentForm.vue'
import HomeroomStudentList from '../components/HomeroomStudentList.vue'

const BASE = '/class-teacher/report-data'

const route = useRoute()
const router = useRouter()

const queryValue = (name: string) => {
  const raw = route.query[name]
  const value = Array.isArray(raw) ? raw[0] : raw
  return typeof value === 'string' && value !== '' ? value : null
}

const rawStudentId = computed(() => queryValue('student'))
const hr = useHomeroomData(rawStudentId)

const studentId = computed(() =>
  hr.classroomId.value ? rawStudentId.value : null,
)
const level = computed<'student' | 'detail'>(() =>
  studentId.value ? 'detail' : 'student',
)

const filterOpen = ref(false)
const form = ref<InstanceType<typeof HomeroomStudentForm> | null>(null)

const position = computed(() =>
  hr.rows.value.findIndex((row) => row.enrollmentId === studentId.value),
)
const previousId = computed(
  () => hr.rows.value[position.value - 1]?.enrollmentId ?? null,
)
const nextId = computed(
  () => hr.rows.value[position.value + 1]?.enrollmentId ?? null,
)
const studentOptions = computed(() =>
  hr.rows.value.map((row) => ({
    value: row.enrollmentId,
    label: row.studentName ?? '-',
  })),
)

function openStudent(enrollmentId: string) {
  void router.push({ path: BASE, query: { student: enrollmentId } })
}

function goBack() {
  if (form.value) form.value.goBack()
  else void router.push({ path: BASE })
}

function navigateBack() {
  void router.push({ path: BASE })
}

function goTo(id: string | null) {
  form.value?.go(id)
}

useBreadcrumbs(() => [
  { title: 'Wali Kelas', href: '#' },
  { title: 'Data Rapor', href: BASE },
  ...(studentId.value
    ? [{ title: hr.editing.value?.studentName ?? 'Siswa', href: '#' }]
    : []),
])

watch(
  hr.classroomId,
  (id) => {
    if (!id && queryValue('student')) void router.replace({ path: BASE })
  },
  { immediate: true },
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            v-if="level === 'detail'"
            label="Kembali ke daftar siswa"
            @click="goBack"
          />
          <CardTitle size="lg">Data Rapor</CardTitle>
        </div>
        <div
          v-if="level === 'detail' && hr.editing.value"
          class="flex shrink-0 items-center gap-2"
        >
          <Button
            variant="outline"
            size="icon"
            aria-label="Siswa sebelumnya"
            :disabled="!previousId"
            @click="goTo(previousId)"
          >
            <ChevronLeft />
          </Button>
          <AppCombobox
            :clearable="false"
            class="w-56"
            :model-value="hr.editing.value.enrollmentId"
            :options="studentOptions"
            aria-label="Pilih siswa"
            placeholder="Pilih siswa"
            search-placeholder="Cari siswa..."
            empty-text="Siswa tidak ditemukan."
            @update:model-value="(v: string | null) => goTo(v)"
          />
          <Button
            variant="outline"
            size="icon"
            aria-label="Siswa berikutnya"
            :disabled="!nextId"
            @click="goTo(nextId)"
          >
            <ChevronRight />
          </Button>
        </div>
      </CardHeader>

      <HomeroomStudentForm
        v-if="level === 'detail' && hr.editing.value"
        ref="form"
        :student="hr.editing.value"
        :students="hr.rows.value"
        :scores="hr.studentScores.value"
        :summary="hr.studentSummary.value"
        :is-even-semester="hr.isEvenSemester.value"
        :saving="hr.saving.value"
        :student-nisn="hr.studentNisn.value"
        :biodata="
          hr.biodataMap.value.get(hr.editing.value.enrollmentId) ?? null
        "
        @save="hr.save"
        @select="openStudent"
        @back="navigateBack"
      />

      <CardContent
        v-else
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <HomeroomStudentList
          v-model:semester-id="hr.selectedSemesterId.value"
          v-model:grade-id="hr.selectedGradeId.value"
          v-model:classroom-id-model="hr.selectedClassroomId.value"
          :rows="hr.rows.value"
          :loading="hr.loading.value"
          :is-even-semester="hr.isEvenSemester.value"
          :cocurricular-activity-count="hr.cocurricularActivityCount.value"
          :semesters="hr.semesters.value"
          :grade-options="hr.gradeOptions.value"
          :classroom-options="hr.classroomOptions.value"
          :classroom-id="hr.classroomId.value"
          @open-student="openStudent"
          @open-filter="filterOpen = true"
        />
      </CardContent>
      <CardFooter
        v-if="level !== 'detail'"
        plain
      />
    </Card>

    <ClassroomScopeFilterDialog
      v-model:open="filterOpen"
      v-model:semester-id="hr.selectedSemesterId.value"
      v-model:grade-id="hr.selectedGradeId.value"
      v-model:classroom-id="hr.selectedClassroomId.value"
      :semesters="hr.semesters.value"
      :grade-options="hr.gradeOptions.value"
      :classrooms="hr.classroomOptions.value"
      without-all
    />
  </div>
</template>
