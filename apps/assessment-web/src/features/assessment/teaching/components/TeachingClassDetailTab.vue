<script setup lang="ts">
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { AssessmentItem } from '@/features/assessment/assessment-item'
import { finalScoreApi } from '@/features/assessment/final-score'
import { useSemestersQuery } from '@/features/lookup/semester'
import type { TeachingAssignment } from '@/features/lookup/teaching-assignment'
import { academicClient, unwrap } from '@/shared/api/clients'
import { teachingQueryKeys } from '../queryKeys'
import TeachingStudentListCard from './TeachingStudentListCard.vue'

const props = defineProps<{
  assignment: TeachingAssignment
  sumatifItems: AssessmentItem[]
  sasItems: AssessmentItem[]
}>()

const { can } = useRoleGuard()
const semestersQuery = useSemestersQuery({
  enabled: computed(() => can('semesters.read')),
})

const classroomQuery = useQuery({
  queryKey: computed(() => [
    'teaching',
    'classroom',
    props.assignment.classroomId,
  ]),
  queryFn: () =>
    unwrap(
      academicClient.GET('/classrooms/{id}', {
        params: { path: { id: props.assignment.classroomId } },
      }),
    ),
  enabled: computed(() => can('classrooms.read')),
  retry: false,
})

const finalScoreQuery = useQuery({
  queryKey: computed(() =>
    teachingQueryKeys.finalScore(
      props.assignment.classroomId,
      props.assignment.subjectId,
      props.assignment.semesterId,
    ),
  ),
  queryFn: () =>
    finalScoreApi.getSubject(
      props.assignment.classroomId,
      props.assignment.subjectId,
      props.assignment.semesterId,
    ),
  enabled: computed(() => can('student-scores.read')),
})

const students = computed(
  () => finalScoreQuery.data.value?.subject?.students ?? [],
)
const studentCount = computed(() => {
  if (students.value.length > 0) return students.value.length
  return (
    props.sumatifItems[0]?.studentCount ?? props.sasItems[0]?.studentCount ?? 0
  )
})

const homeroomTeacher = computed(() => {
  const supervisors = classroomQuery.data.value?.classroomSupervisors ?? []
  const match =
    supervisors.find((s) => s.semesterId === props.assignment.semesterId) ??
    supervisors[0]
  const user = match?.employee?.user
  return user?.profile?.name?.trim() || user?.identifier?.trim() || '-'
})

const academicYearName = computed(
  () => props.assignment.semester?.academicYear?.name ?? '-',
)
const curriculumName = computed(
  () => props.assignment.classroom?.curriculumName?.trim() || '-',
)
const semesterName = computed(() => {
  const match = semestersQuery.data.value?.find(
    (s) => s.id === props.assignment.semesterId,
  )
  const raw = match?.type?.name?.trim()
  if (!raw) return '-'
  if (raw.toUpperCase() === 'ODD') return 'Ganjil'
  if (raw.toUpperCase() === 'EVEN') return 'Genap'
  return raw
})
</script>

<template>
  <div class="space-y-4">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Rincian Kelas</CardTitle>
      </CardHeader>

      <CardContent variant="standard">
        <dl class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Tahun Ajaran
            </dt>
            <dd class="mt-0.5">
              {{ academicYearName }}
            </dd>
          </div>

          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Semester
            </dt>
            <dd class="mt-0.5">
              {{ semesterName }}
            </dd>
          </div>

          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Kurikulum
            </dt>
            <dd class="mt-0.5 truncate">{{ curriculumName }}</dd>
          </div>

          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Wali Kelas
            </dt>
            <dd class="mt-0.5 truncate">
              {{ homeroomTeacher }}
            </dd>
          </div>

          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Jumlah Siswa
            </dt>
            <dd class="mt-0.5">{{ studentCount }} siswa</dd>
          </div>

          <div>
            <dt class="text-[var(--text-label)] text-muted-foreground">
              Mata Pelajaran
            </dt>
            <dd class="mt-0.5 truncate">
              {{ assignment.subject?.name ?? '-' }}
            </dd>
          </div>
        </dl>
      </CardContent>
    </Card>

    <TeachingStudentListCard
      :students="students"
      :loading="finalScoreQuery.isPending.value"
    />
  </div>
</template>
