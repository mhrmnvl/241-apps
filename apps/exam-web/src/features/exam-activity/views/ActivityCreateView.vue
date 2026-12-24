<script setup lang="ts">
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useRouteCategory } from '@/features/exam-shared/useRouteCategory'
import { toast } from 'vue-sonner'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  CardFooter,
} from '@mts241alikhlash/ui/card'
import { classroomApi } from '@/features/lookup/classroom'
import { semesterApi } from '@/features/lookup/semester'
import { subjectApi } from '@/features/lookup/subject'
import { examPackageApi } from '@/features/exam-package/api/examPackageApi'
import { examEventService } from '@/features/exam-event/services/examEventService'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import ActivityForm from '../components/ActivityForm.vue'
import { examActivityApi } from '../api/examActivityApi'
import type {
  ActivityCreatePayload,
  ClassroomOption,
  EventOption,
  GradeOption,
  PackageOption,
  SubjectOption,
} from '../types'

const { hasPermission } = useAuthSession()
const route = useRoute()
const router = useRouter()
const { category, sectionPrefix } = useRouteCategory()
const fixedEventId = computed(() =>
  typeof route.query.event === 'string' ? route.query.event : '',
)
const semesterId = ref('')
const grades = ref<GradeOption[]>([])
const classrooms = ref<ClassroomOption[]>([])
const packages = ref<PackageOption[]>([])
const subjects = ref<SubjectOption[]>([])
const events = ref<EventOption[]>([])
const isAdmin = computed(() => hasPermission('exam-schedules.manage-all'))
const canManageEvents = computed(() => hasPermission('exam-events.manage'))
const submitting = ref(false)
const error = ref<string | null>(null)

async function load(): Promise<void> {
  const [semesters, rooms, packs, subjectList] = await Promise.all([
    fetchAllPages((page, limit) => semesterApi.getSemesters({ page, limit })),
    fetchAllPages((page, limit) => classroomApi.getClassrooms({ page, limit })),
    fetchAllPages((page, limit) => examPackageApi.getPackages({ page, limit })),
    fetchAllPages((page, limit) => subjectApi.getSubjects({ page, limit })),
  ])
  subjects.value = subjectList.map((item) => ({
    id: item.id,
    label: item.name,
  }))

  const activeSemester = findActive(semesters)
  semesterId.value = activeSemester?.id ?? ''
  if (!activeSemester) {
    error.value =
      'Belum ada semester aktif. Aktifkan satu lewat menu Periode Akademik.'
  }
  if (semesterId.value !== '' && category.value === 'EXAM') {
    const activeEvents = await examEventService.loadEventOptions(
      semesterId.value,
    )
    events.value = activeEvents.map((item) => ({
      id: item.id,
      name: item.name,
      type: item.type,
    }))
  } else {
    events.value = []
  }

  classrooms.value = rooms.map((room) => ({
    id: room.id,
    gradeId: room.gradeId,
    label: room.name ?? room.displayName,
  }))

  const seen = new Map<string, GradeOption>()
  for (const room of rooms) {
    if (room.grade !== undefined && room.grade !== null) {
      seen.set(room.gradeId, {
        id: room.gradeId,
        label: gradeText(room.grade.name),
      })
    }
  }
  grades.value = [...seen.values()].sort((left, right) =>
    left.label.localeCompare(right.label),
  )

  packages.value = packs.map((item) => ({
    id: item.id,
    subjectId: item.subjectId,
    label: item.title,
  }))
}

async function submit(payload: ActivityCreatePayload): Promise<void> {
  submitting.value = true
  error.value = null
  try {
    const created = await examActivityApi.create(payload)
    const needsAssign =
      !payload.packageId && (payload.classroomIds ?? []).length > 0
    if (!needsAssign) {
      toast.success(
        payload.packageId
          ? 'Kegiatan disimpan dan jadwal kelas dibuat'
          : 'Kegiatan disimpan',
      )
    } else {
      try {
        await examActivityApi.assignClassrooms(created.id, {
          classroomIds: [...(payload.classroomIds ?? [])],
        })
        toast.success('Kegiatan disimpan dan jadwal kelas dibuat')
      } catch (err: unknown) {
        toast.error(
          `Kegiatan sudah disimpan, tetapi kelas belum ditetapkan. ${readServiceError(err, 'Terjadi kesalahan.')} Gunakan Tetapkan kelas di halaman detail kegiatan.`,
        )
      }
    }
    void router.push(`${sectionPrefix.value}/activities/${created.id}`)
  } catch (err: unknown) {
    error.value = readServiceError(err, 'Kegiatan gagal disimpan.')
    toast.error(error.value)
  } finally {
    submitting.value = false
  }
}

onMounted(load)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Buat Kegiatan</CardTitle>
        <Button
          v-if="semesterId !== ''"
          type="submit"
          form="activity-form"
          class="shrink-0"
          :disabled="submitting"
        >
          Simpan
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <p
          v-if="error !== null"
          role="alert"
          class="text-control text-destructive"
        >
          {{ error }}
        </p>
        <ActivityForm
          v-if="semesterId !== ''"
          :semester-id="semesterId"
          :grades="grades"
          :classrooms="classrooms"
          :packages="packages"
          :subjects="subjects"
          :events="events"
          :category="category"
          :fixed-event-id="fixedEventId"
          :is-admin="isAdmin"
          :can-manage-events="canManageEvents"
          :submitting="submitting"
          @submit="submit"
        />
        <p v-else-if="error === null">
          Memuat data tingkat, kelas, dan paket soal…
        </p>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
