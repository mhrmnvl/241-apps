<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref, watch } from 'vue'
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import { Switch } from '@mts241alikhlash/ui/switch'
import { examActivityApi } from '../api/examActivityApi'
import type { ExamPolicy } from '../types'
import {
  POLICY_NUMBER_FIELDS as NUMBER_FIELDS,
  POLICY_SWITCH_FIELDS as SWITCH_FIELDS,
  examPolicySchema,
  type PolicyNumberKey as NumberKey,
} from '@/features/exam-shared/examPolicyFields'

const props = defineProps<{
  open: boolean
  activityId: string
  policy: ExamPolicy
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  saved: [policy: ExamPolicy]
}>()

const formSchema = toTypedSchema(examPolicySchema)

function initialValues(policy: ExamPolicy) {
  const numbers = Object.fromEntries(
    NUMBER_FIELDS.map((field) => [
      field.key,
      policy[field.key] ?? field.fallback,
    ]),
  ) as Record<NumberKey, number>
  return {
    ...numbers,
    shuffleQuestions: policy.shuffleQuestions ?? true,
    shuffleChoices: policy.shuffleChoices ?? true,
    allowWeb: policy.allowWeb ?? true,
  }
}

const { handleSubmit, isSubmitting, values, setFieldValue, resetForm } =
  useForm({
    validationSchema: formSchema,
    initialValues: initialValues(props.policy),
  })

const saveError = ref<string | null>(null)

watch(
  () => [props.open, props.policy] as const,
  () => {
    saveError.value = null
    resetForm({ values: initialValues(props.policy) })
  },
)

const onSubmit = handleSubmit(async (form) => {
  saveError.value = null
  try {
    const response = await examActivityApi.updatePolicy(props.activityId, {
      ...form,
    })
    emit('saved', response.policy)
    emit('update:open', false)
  } catch (err: unknown) {
    saveError.value = readServiceError(
      err,
      'Kebijakan kegiatan gagal disimpan.',
    )
  }
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>Ubah Kebijakan Kegiatan</DialogTitle>
        <DialogDescription>
          Sesuaikan angka pengawasan dan batas pelanggaran untuk kegiatan ini.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <Alert
          v-if="saveError"
          variant="destructive"
        >
          <AlertDescription>{{ saveError }}</AlertDescription>
        </Alert>

        <form
          id="activity-policy-form"
          class="grid gap-4 sm:grid-cols-2"
          @submit.prevent="onSubmit"
        >
          <FloatingField
            v-for="field in NUMBER_FIELDS"
            :key="field.key"
            v-slot="{ value, handleChange }"
            :name="field.key"
            :label="field.label"
            required
          >
            <div class="content-start">
              <FormControl>
                <FormattedNumberInput
                  :model-value="typeof value === 'number' ? value : null"
                  :suffix="field.suffix"
                  @update:model-value="handleChange"
                />
              </FormControl>
            </div>
          </FloatingField>

          <label
            v-for="field in SWITCH_FIELDS"
            :key="field.key"
            class="flex items-center gap-2 text-control"
          >
            <Switch
              :model-value="values[field.key]"
              :aria-label="field.label"
              @update:model-value="setFieldValue(field.key, $event)"
            />
            <span>{{ field.label }}</span>
          </label>
        </form>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="isSubmitting"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="activity-policy-form"
          :disabled="isSubmitting"
        >
          {{ isSubmitting ? 'Menyimpan…' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
