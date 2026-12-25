<script setup lang="ts">
import { watch } from 'vue'
import { Loader2, Save } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { useAssessmentWeights } from '../composables/useAssessmentWeights'
import { assessmentWeightSchema } from '../schemas/assessmentWeightSchema'
import type { SumatifType, WeightPart } from '../types'
import AssessmentWeightPartsList from './AssessmentWeightPartsList.vue'
import AssessmentWeightSimulation from './AssessmentWeightSimulation.vue'
import AssessmentWeightSumatifBox from './AssessmentWeightSumatifBox.vue'

const props = defineProps<{
  teachingAssignmentId: string | null
  subjectName?: string
  classroomCode?: string
}>()

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ saved: [teachingAssignmentId: string] }>()

const state = useAssessmentWeights()

const { handleSubmit, resetForm, setValues } = useForm({
  validationSchema: toTypedSchema(assessmentWeightSchema),
  initialValues: { SUMATIF: 0, FINAL: 0 },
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
  type: SumatifType,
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
  <Dialog v-model:open="open">
    <DialogContent
      size="xl"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>Bobot Penilaian</DialogTitle>
        <DialogDescription>
          <template v-if="subjectName && classroomCode">
            Atur bobot Sumatif dan ASAS untuk {{ subjectName }} ({{
              classroomCode
            }}) agar total 100%, sama seperti bobot di RDM.
          </template>
          <template v-else>
            Atur bobot Sumatif dan ASAS agar total 100%, sama seperti bobot di
            RDM.
          </template>
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div
          v-if="!teachingAssignmentId || state.loading.value"
          class="flex items-center justify-center py-6 text-muted-foreground"
        >
          <Loader2 class="size-5 animate-spin" />
        </div>

        <form
          v-else
          id="assessment-weight-form"
          class="space-y-4"
          @submit.prevent="onSubmit"
        >
          <div class="grid gap-4 sm:grid-cols-2 sm:items-stretch">
            <AssessmentWeightPartsList
              :weights="state.weights.value"
              :total="state.total.value"
              :is-balanced="state.isBalanced.value"
              :remaining="state.remaining.value"
              @apply-default="handleApplyDefault"
              @update-weight="setWeight"
            />

            <AssessmentWeightSumatifBox
              :shares="state.shares.value"
              :shares-total="state.sharesTotal.value"
              :shares-valid="state.sharesValid.value"
              @update="setShare"
            />
          </div>

          <AssessmentWeightSimulation
            :weights="state.weights.value"
            :is-balanced="state.isBalanced.value"
          />
        </form>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="state.isSaving.value"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="assessment-weight-form"
          :disabled="
            state.isSaving.value ||
            !state.isBalanced.value ||
            !state.sharesValid.value
          "
        >
          <Loader2
            v-if="state.isSaving.value"
            class="size-4 animate-spin"
          />
          <Save v-else />
          Simpan
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
