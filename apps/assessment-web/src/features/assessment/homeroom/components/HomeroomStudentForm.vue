<script setup lang="ts">
import { toRef, useId } from 'vue'
import { Loader2, Save } from '@lucide/vue'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import { CardContent, CardFooter } from '@mts241alikhlash/ui/card'
import { useHomeroomStudentDraft } from '../composables/useHomeroomStudentDraft'
import type {
  HomeroomStudentDto,
  StudentBiodataDto,
  StudentScoreSummary,
  StudentSubjectScore,
} from '../types'
import HomeroomBiodataSection from './HomeroomBiodataSection.vue'
import HomeroomExtrasSection from './HomeroomExtrasSection.vue'
import HomeroomPersonalitySection from './HomeroomPersonalitySection.vue'
import HomeroomPromotionSection from './HomeroomPromotionSection.vue'
import HomeroomScoresSection from './HomeroomScoresSection.vue'

const props = defineProps<{
  student: HomeroomStudentDto
  students: HomeroomStudentDto[]
  scores: StudentSubjectScore[]
  summary: StudentScoreSummary
  isEvenSemester: boolean
  saving: boolean
  studentNisn: string | null
  biodata: StudentBiodataDto | null
}>()

const emit = defineEmits<{
  save: [student: HomeroomStudentDto]
  select: [enrollmentId: string]
}>()

const id = useId()
const { form, pendingId, go, discard, cancelSwitch, buildPayload } =
  useHomeroomStudentDraft(toRef(props, 'student'), (enrollmentId) =>
    emit('select', enrollmentId),
  )

defineExpose({ go })

function submit() {
  emit('save', buildPayload())
}
</script>

<template>
  <CardContent
    variant="standard"
    class="min-h-0 flex-1 space-y-4 overflow-auto"
  >
    <HomeroomBiodataSection
      :student="student"
      :student-nisn="studentNisn"
      :biodata="biodata"
    />

    <HomeroomScoresSection
      :scores="scores"
      :summary="summary"
      :student-count="students.length"
    />

    <form
      :id="`${id}-form`"
      class="space-y-4"
      @submit.prevent="submit"
    >
      <HomeroomPersonalitySection v-model="form" />
      <HomeroomExtrasSection
        :cocurriculars="student.cocurriculars"
        :extracurriculars="form.extracurriculars"
        :achievements="student.achievements"
      />
      <HomeroomPromotionSection
        v-model="form"
        :is-even-semester="isEvenSemester"
      />
    </form>
  </CardContent>

  <CardFooter class="justify-end gap-2">
    <Button
      type="button"
      :disabled="saving"
      @click="submit"
    >
      <Loader2
        v-if="saving"
        class="animate-spin"
      />
      <Save v-else />
      Simpan
    </Button>
  </CardFooter>

  <AlertDialog :open="pendingId !== null">
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Buang perubahan?</AlertDialogTitle>
        <AlertDialogDescription>
          Perubahan siswa ini belum disimpan.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel @click="cancelSwitch">Batal</AlertDialogCancel>
        <AlertDialogAction @click="discard">Buang</AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
