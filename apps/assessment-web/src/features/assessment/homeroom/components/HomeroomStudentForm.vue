<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'
import { computed, toRef, useId } from 'vue'
import { Loader2, Save } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import { CardContent, CardFooter } from '@mts241alikhlash/ui/card'
import { useHomeroomStudentDraft } from '../composables/useHomeroomStudentDraft'
import type {
  HomeroomStudentDto,
  StudentPersonalDataDto,
  StudentScoreSummary,
  StudentSubjectScore,
} from '../types'
import HomeroomPersonalDataSection from './HomeroomPersonalDataSection.vue'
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
  personalData: StudentPersonalDataDto | null
}>()

const emit = defineEmits<{
  save: [student: HomeroomStudentDto]
  select: [enrollmentId: string]
  back: []
}>()

const { can } = useRoleGuard()
const canManage = computed(() => can('homeroom-records.manage'))
const id = useId()
const { form, pendingTarget, go, goBack, discard, cancelSwitch, buildPayload } =
  useHomeroomStudentDraft(
    toRef(props, 'student'),
    (enrollmentId) => emit('select', enrollmentId),
    () => emit('back'),
  )

defineExpose({ go, goBack })

function submit() {
  if (!canManage.value) return
  emit('save', buildPayload())
}
</script>

<template>
  <CardContent
    variant="standard"
    class="min-h-0 flex-1 space-y-4 overflow-auto"
  >
    <HomeroomPersonalDataSection
      :student="student"
      :student-nisn="studentNisn"
      :personal-data="personalData"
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
      <fieldset
        :disabled="!canManage"
        class="space-y-4"
      >
        <HomeroomPersonalitySection
          v-model="form"
          :disabled="!canManage"
        />
        <HomeroomExtrasSection
          :cocurriculars="student.cocurriculars"
          :extracurriculars="form.extracurriculars"
          :achievements="student.achievements"
        />
        <HomeroomPromotionSection
          v-model="form"
          :is-even-semester="isEvenSemester"
          :disabled="!canManage"
        />
      </fieldset>
    </form>
  </CardContent>

  <CardFooter
    v-if="canManage"
    class="justify-end gap-2"
  >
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
  <CardFooter
    v-else
    plain
  />

  <ConfirmDialog
    :open="pendingTarget !== null"
    title="Buang perubahan?"
    description="Perubahan siswa ini belum disimpan."
    confirm-label="Buang"
    destructive
    @update:open="cancelSwitch"
    @confirm="discard"
  />
</template>
