<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { AlertCircle, Loader2, Save } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { toast } from 'vue-sonner'
import StudentScoreConfirmDialog from '../components/StudentScoreConfirmDialog.vue'
import StudentScoreRosterTable from '../components/StudentScoreRosterTable.vue'
import { useStudentScoreGrading } from '../composables/useStudentScoreGrading'

const route = useRoute()
const router = useRouter()
const { can } = useRoleGuard()
const canManage = computed(() =>
  can('student-scores.manage', 'student-scores.manage-assigned'),
)

const assessmentItemId = computed(() => String(route.params.assessmentItemId))
const confirmOpen = ref(false)

const {
  assessmentItem,
  roster,
  loading,
  failure,
  isSaving,
  formError,
  saveRoster,
} = useStudentScoreGrading(assessmentItemId)

const isExam = computed(
  () =>
    route.query.category === 'exam' ||
    assessmentItem.value?.type === 'MIDTERM' ||
    assessmentItem.value?.type === 'FINAL',
)
const backPath = computed(() =>
  isExam.value ? '/exam-score' : '/assessment/items',
)
const backQuery = computed(() => {
  const query: Record<string, string> = {}
  for (const key of ['type', 'subject', 'grade', 'classroom'] as const) {
    const value = route.query[key]
    if (typeof value === 'string' && value) {
      query[key] = value
    }
  }
  return query
})
const backLocation = computed(() => ({
  path: backPath.value,
  query: backQuery.value,
}))
const backLabel = computed(() =>
  isExam.value ? 'Kembali ke Nilai Ujian' : 'Kembali ke Butir Penilaian',
)

useBreadcrumbs(() => [
  { title: 'Penilaian', href: '#' },
  { title: isExam.value ? 'Ujian' : 'Penilaian Harian', href: '#' },
  {
    title: isExam.value ? 'Nilai Ujian' : 'Butir Penilaian',
    href: backPath.value,
  },
  { title: assessmentItem.value?.name ?? 'Nilai', href: route.path },
])

const scoredCount = computed(
  () =>
    roster.value.filter(
      (row) =>
        (row.score !== null && row.score !== undefined) ||
        (row.adjustedScore !== null && row.adjustedScore !== undefined),
    ).length,
)
const unscoredCount = computed(() => roster.value.length - scoredCount.value)
const notedCount = computed(
  () => roster.value.filter((row) => Boolean(row.note?.trim())).length,
)

async function handleSave() {
  const result = await saveRoster()
  if (result.success) {
    toast.success('Nilai siswa berhasil disimpan.')
  } else if ('empty' in result && result.empty) {
    toast.info('Belum ada nilai atau catatan untuk disimpan.')
  }
}

async function confirmSave() {
  confirmOpen.value = false
  await handleSave()
}
</script>

<template>
  <PageCard
    :title="assessmentItem?.name ?? 'Nilai Siswa'"
    :back-label="backLabel"
    @back="router.push(backLocation)"
  >
    <Alert
      v-if="formError"
      variant="destructive"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>{{ formError }}</AlertDescription>
    </Alert>

    <ServiceUnavailable
      v-if="failure.isLoadingError.value"
      subject="Nilai siswa"
      message="Terjadi kesalahan saat mengambil daftar nilai siswa."
      :retry="failure.refetch"
      :is-retrying="failure.isFetching.value"
    />

    <StudentScoreRosterTable
      v-else
      v-model:rows="roster"
      :loading="loading"
      :max-score="assessmentItem?.maxScore ?? 100"
      :readonly="!canManage"
    />

    <template
      v-if="roster.length > 0 && canManage"
      #footer
    >
      <div
        class="flex min-w-0 flex-1 flex-wrap items-center justify-between gap-2"
      >
        <p class="text-control text-muted-foreground">
          <span class="font-medium text-foreground">{{ scoredCount }}</span>
          dari
          <span class="font-medium text-foreground">{{ roster.length }}</span>
          siswa sudah dinilai
        </p>

        <Button
          :disabled="isSaving || loading"
          @click="confirmOpen = true"
        >
          <Loader2
            v-if="isSaving"
            class="size-4 animate-spin"
          />
          <Save
            v-else
            class="size-4"
          />
          {{ isSaving ? 'Menyimpan...' : 'Simpan' }}
        </Button>
      </div>
    </template>

    <template #dialogs>
      <StudentScoreConfirmDialog
        v-model:open="confirmOpen"
        :total-count="roster.length"
        :scored-count="scoredCount"
        :unscored-count="unscoredCount"
        :noted-count="notedCount"
        :is-saving="isSaving"
        @confirm="confirmSave"
      />
    </template>
  </PageCard>
</template>
