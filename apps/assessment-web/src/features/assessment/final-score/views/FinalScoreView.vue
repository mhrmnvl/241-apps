<script setup lang="ts">
import { computed, ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { CloudUpload, Loader2, Pencil, Printer, Save, Send } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { ClassroomScopeFilterDialog } from '@/features/lookup/classroom'
import { rdmApi, rdmKeys, RdmPushDialog } from '../../rdm'
import FinalScoreDetailDialog from '../components/FinalScoreDetailDialog.vue'
import FinalScoreSendDialog from '../components/FinalScoreSendDialog.vue'
import FinalScoreTable from '../components/FinalScoreTable.vue'
import SubjectFilter from '../components/SubjectFilter.vue'
import { useFinalScores } from '../composables/useFinalScores'
import type { FinalScoreStudentDto } from '../types'

const { can } = useRoleGuard()
const fs = useFinalScores()
const filterOpen = ref(false)
const confirmSendOpen = ref(false)
const detailOpen = ref(false)
const detailStudent = ref<FinalScoreStudentDto | null>(null)
const rdmOpen = ref(false)

const rdmAccountQuery = useQuery({
  queryKey: rdmKeys.account(),
  queryFn: () => rdmApi.getAccount(),
  enabled: computed(() => can('assessment-items.rdm')),
  retry: false,
})
const rdmConfigured = computed(
  () => rdmAccountQuery.data.value?.configured ?? false,
)

function openStudent(student: FinalScoreStudentDto) {
  detailStudent.value = student
  detailOpen.value = true
}

async function confirmSend() {
  await fs.sendToHomeroom()
  confirmSendOpen.value = false
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="min-w-0">
          <CardTitle size="lg">Nilai Akhir</CardTitle>
          <p
            v-if="fs.sendStatus.value"
            class="text-muted-foreground mt-1 text-sm"
          >
            {{ fs.sendStatus.value }}
          </p>
        </div>
        <div
          v-if="fs.current.value && !fs.editing.value"
          class="flex shrink-0 gap-2"
        >
          <Button
            variant="outline"
            :disabled="fs.studentRows.value.length === 0 || fs.printing.value"
            @click="fs.print"
          >
            <Printer />
            Cetak
          </Button>
          <Button
            v-if="fs.current.value.canEditManual"
            variant="outline"
            @click="fs.startEditing"
          >
            <Pencil />
            Ubah
          </Button>
          <Button
            v-if="fs.current.value.canEditManual"
            :disabled="fs.studentRows.value.length === 0 || fs.sending.value"
            @click="confirmSendOpen = true"
          >
            <Send />
            Kirim ke Wali Kelas
          </Button>
          <Button
            v-if="
              rdmConfigured &&
              fs.current.value.canEditManual &&
              fs.current.value.submission &&
              fs.current.value.teachingAssignmentId
            "
            variant="outline"
            @click="rdmOpen = true"
          >
            <CloudUpload />
            Kirim ke RDM
          </Button>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <FinalScoreTable
          v-model:semester-id="fs.selectedSemesterId.value"
          v-model:grade-id="fs.selectedGradeId.value"
          v-model:classroom-id-model="fs.selectedClassroomId.value"
          v-model:subject-id="fs.selectedSubjectId.value"
          :rows="fs.studentRows.value"
          :loading="fs.loading.value"
          :editing="fs.editing.value"
          :draft="fs.draft.value"
          :semesters="fs.semesters.value"
          :grade-options="fs.gradeOptions.value"
          :classroom-options="fs.classroomOptions.value"
          :classroom-id="fs.classroomId.value"
          :subjects="fs.subjects.value"
          :empty-message="fs.emptyMessage.value"
          @update-draft="fs.updateDraft"
          @open-student="openStudent"
          @open-filter="filterOpen = true"
        />
      </CardContent>

      <CardFooter
        v-if="fs.editing.value"
        class="justify-end gap-2"
      >
        <Button
          variant="outline"
          :disabled="fs.saving.value"
          @click="fs.editing.value = false"
        >
          Batal
        </Button>
        <Button
          :disabled="fs.saving.value"
          @click="fs.saveManual"
        >
          <Loader2
            v-if="fs.saving.value"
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

    <FinalScoreSendDialog
      v-model:open="confirmSendOpen"
      :subject-name="fs.current.value?.subjectName"
      :sending="fs.sending.value"
      @confirm="confirmSend"
    />

    <FinalScoreDetailDialog
      v-model:open="detailOpen"
      :student="detailStudent"
      :subject-name="fs.current.value?.subjectName ?? 'Mata Pelajaran'"
      :passing-score="fs.current.value?.passingScore ?? null"
    />

    <ClassroomScopeFilterDialog
      v-model:open="filterOpen"
      v-model:semester-id="fs.selectedSemesterId.value"
      v-model:grade-id="fs.selectedGradeId.value"
      v-model:classroom-id="fs.selectedClassroomId.value"
      :semesters="fs.semesters.value"
      :grade-options="fs.gradeOptions.value"
      :classrooms="fs.classroomOptions.value"
      without-all
    >
      <SubjectFilter
        v-model="fs.selectedSubjectId.value"
        :subjects="fs.subjects.value"
        :disabled="!fs.classroomId.value || fs.subjects.value.length === 1"
        full-width
      />
    </ClassroomScopeFilterDialog>

    <RdmPushDialog
      v-if="fs.current.value?.teachingAssignmentId"
      v-model:open="rdmOpen"
      :teaching-assignment-id="fs.current.value.teachingAssignmentId"
      :title="fs.current.value.subjectName"
    />
  </div>
</template>
