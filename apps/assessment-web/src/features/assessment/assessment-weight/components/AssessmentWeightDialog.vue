<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { computed, watch } from 'vue'
import { Loader2 } from '@lucide/vue'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { useAssessmentWeights } from '../composables/useAssessmentWeights'
import { assessmentWeightSchema } from '../schemas/assessmentWeightSchema'
import type { SummativeType, WeightPart } from '../types'
import AssessmentWeightPartsList from './AssessmentWeightPartsList.vue'
import AssessmentWeightSimulation from './AssessmentWeightSimulation.vue'
import AssessmentWeightSummativeBox from './AssessmentWeightSummativeBox.vue'

const props = defineProps<{
  teachingAssignmentId: string | null
  subjectName?: string
  classroomCode?: string
}>()

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ saved: [teachingAssignmentId: string] }>()

const state = useAssessmentWeights()

const description = computed(() => {
  const target =
    props.subjectName && props.classroomCode
      ? ` untuk ${props.subjectName} (${props.classroomCode})`
      : ''
  return `Atur bobot Sumatif dan ASAS${target} agar total 100%, sama seperti bobot di RDM.`
})

const { handleSubmit, resetForm, setValues } = useForm({
  validationSchema: toTypedSchema(assessmentWeightSchema),
  initialValues: { SUMMATIVE: 0, FINAL: 0 },
})

watch(
  [open, () => props.teachingAssignmentId],
  async ([isOpen, assignmentId]) => {
    if (!isOpen || !assignmentId) return
    if (!(await state.fetch(assignmentId))) {
      open.value = false
      return
    }
    resetForm({ values: { ...state.weights.value } })
  },
  { immediate: true },
)

function setWeight(part: WeightPart, value: number) {
  state.weights.value = {
    ...state.weights.value,
    [part]: Math.min(Math.max(value, 0), 100),
  }
}

function setShare(
  type: SummativeType,
  value: string | number | null | undefined,
) {
  const numeric = Number(value ?? 0)
  state.shares.value = {
    ...state.shares.value,
    [type]: Number.isFinite(numeric) ? Math.min(Math.max(numeric, 0), 100) : 0,
  }
}

function handleApplyDefault() {
  state.applyDefault()
  setValues({ ...state.weights.value })
}

const onSubmit = handleSubmit(async (values) => {
  if (!props.teachingAssignmentId) return
  state.weights.value = { ...values }
  const saved = await state.save(props.teachingAssignmentId)
  if (saved) {
    emit('saved', props.teachingAssignmentId)
    open.value = false
  }
})
</script>

<template>
  <FormDialog
    v-model:open="open"
    title="Bobot Penilaian"
    :description="description"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="state.isSaving.value"
    :submit-disabled="
      state.loading.value || !state.isBalanced.value || !state.sharesValid.value
    "
    size="xl"
    @open-auto-focus.prevent
    @submit="onSubmit"
  >
    <div
      v-if="!teachingAssignmentId || state.loading.value"
      class="flex items-center justify-center py-6 text-muted-foreground"
    >
      <Loader2 class="size-5 animate-spin" />
    </div>

    <template v-else>
      <div class="grid gap-4 sm:grid-cols-2 sm:items-stretch">
        <AssessmentWeightPartsList
          :weights="state.weights.value"
          :total="state.total.value"
          :is-balanced="state.isBalanced.value"
          :remaining="state.remaining.value"
          @apply-default="handleApplyDefault"
          @update-weight="setWeight"
        />

        <AssessmentWeightSummativeBox
          :shares="state.shares.value"
          :shares-total="state.sharesTotal.value"
          :shares-valid="state.sharesValid.value"
          @update="setShare"
        />
      </div>

      <AssessmentWeightSimulation
        :weights="state.weights.value"
        :is-balanced="state.isBalanced.value"
      /> </template
  ></FormDialog>
</template>
