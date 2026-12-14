<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Info, Loader2, Pencil, Save } from '@lucide/vue'
import { useSsoApps } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import ScoreAdjustmentTable from '../components/ScoreAdjustmentTable.vue'
import ScoreListFilterDialog from '../components/ScoreListFilterDialog.vue'
import { useScoreAdjustments } from '../composables/useScoreAdjustments'
import { useScoreList } from '../composables/useScoreList'
import { useScoreLookups } from '../composables/useScoreLookups'
import { withAbsentStudents } from '../composables/withAbsentStudents'
import type { ExamScore } from '../types'

const page = ref(1)
const pageSize = ref(25)
const semesterId = ref('')
const search = ref('')
const filterOpen = ref(false)

const { scores, loading, listError, refresh } = useScoreList({ semesterId })
const {
  canSemesters,
  hasLimitedLookups,
  periodKey,
  gradeId,
  classroomId,
  subjectId,
  periodOptions,
  gradeOptions,
  classroomOptions,
  subjectOptions,
  inClassroom,
  roster,
  nisnByStudent,
  isSelectionComplete,
  adjustmentScope,
  activeFiltersCount,
  emptyMessage,
  resetFilters,
} = useScoreLookups(semesterId, scores, search)

const rawSelectedRows = computed<ExamScore[]>(() =>
  isSelectionComplete.value
    ? withAbsentStudents(
        inClassroom.value.filter((row) => row.subjectId === subjectId.value),
        roster.value,
      )
    : [],
)

const {
  adjustments,
  adjustedByStudent,
  editing,
  draft,
  saving,
  startEditing,
  saveAdjustments,
} = useScoreAdjustments(adjustmentScope, rawSelectedRows)

const rows = computed<ExamScore[]>(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  return rawSelectedRows.value
    .map((row) => ({
      ...row,
      adjustedScore: adjustedByStudent.value.get(row.studentId) ?? null,
    }))
    .filter(
      (row) =>
        !keyword ||
        (row.studentName ?? '').toLocaleLowerCase('id').includes(keyword) ||
        (row.studentNis ?? '').toLocaleLowerCase('id').includes(keyword),
    )
    .sort((a, b) =>
      (a.studentName ?? '').localeCompare(b.studentName ?? '', 'id', {
        numeric: true,
      }),
    )
})

watch([semesterId, search, periodKey, gradeId, classroomId, subjectId], () => {
  page.value = 1
})

const { apps: ssoApps, load: loadSsoApps } = useSsoApps()
const offlineScoresUrl = computed(() => {
  const exam = ssoApps.value.find((app) => app.key === 'exam')
  return exam ? new URL('/exam/offline-scores', exam.url).toString() : null
})

function setDraft(studentId: string, value: string) {
  draft.value[studentId] = value
}

onMounted(() => void loadSsoApps())
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Nilai Ujian</CardTitle>
        <div
          v-if="!editing"
          class="flex shrink-0 gap-2"
        >
          <Button
            v-if="offlineScoresUrl"
            variant="outline"
            as-child
          >
            <a :href="offlineScoresUrl">Isi Nilai Offline</a>
          </Button>
          <Button
            v-if="adjustments?.canEdit && rawSelectedRows.length > 0"
            @click="startEditing"
          >
            <Pencil />
            Ubah
          </Button>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <Alert v-if="hasLimitedLookups">
          <Info class="size-4" />
          <AlertDescription>
            Sebagian data referensi tidak dapat dimuat karena izin akun
            terbatas; filter ditampilkan dari data nilai ujian yang tersedia.
          </AlertDescription>
        </Alert>

        <div
          v-if="listError"
          class="space-y-3 rounded-md border p-4"
          role="alert"
        >
          <p class="text-control">{{ listError }}</p>
          <Button
            variant="outline"
            @click="refresh()"
          >
            Coba lagi
          </Button>
        </div>

        <ScoreAdjustmentTable
          v-else
          v-model:page="page"
          v-model:page-size="pageSize"
          v-model:search="search"
          v-model:semester-id="semesterId"
          v-model:period-key="periodKey"
          v-model:grade-id="gradeId"
          v-model:classroom-id="classroomId"
          v-model:subject-id="subjectId"
          :rows="rows"
          :loading="loading"
          :empty-message="emptyMessage"
          :can-semesters="canSemesters"
          :active-filters-count="activeFiltersCount"
          :period-options="periodOptions"
          :grade-options="gradeOptions"
          :classroom-options="classroomOptions"
          :subject-options="subjectOptions"
          :nisn-by-student="nisnByStudent"
          :editing="editing"
          :draft="draft"
          @open-filter="filterOpen = true"
          @set-draft="setDraft"
        />
      </CardContent>

      <CardFooter
        v-if="editing"
        class="justify-end gap-2"
      >
        <Button
          variant="outline"
          :disabled="saving"
          @click="editing = false"
        >
          Batal
        </Button>
        <Button
          :disabled="saving"
          @click="saveAdjustments"
        >
          <Loader2
            v-if="saving"
            class="animate-spin"
          />
          <Save v-else />
          Simpan
        </Button>
      </CardFooter>
      <CardFooter
        v-else
        plain
      />
    </Card>

    <ScoreListFilterDialog
      v-model:open="filterOpen"
      v-model:semester-id="semesterId"
      v-model:period-key="periodKey"
      v-model:grade-id="gradeId"
      v-model:classroom-id="classroomId"
      v-model:subject-id="subjectId"
      :can-semesters="canSemesters"
      :active-filters-count="activeFiltersCount"
      :period-options="periodOptions"
      :grade-options="gradeOptions"
      :classroom-options="classroomOptions"
      :subject-options="subjectOptions"
      @reset="resetFilters"
    />
  </div>
</template>
