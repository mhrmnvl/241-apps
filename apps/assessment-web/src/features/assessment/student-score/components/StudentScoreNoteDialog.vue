<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import {
  studentScoreNoteSchema,
  type StudentScoreNoteValues,
} from '../schemas/studentScoreNoteSchema'
import type { StudentNoteTarget } from '../types'

const props = defineProps<{
  open: boolean
  student: StudentNoteTarget | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  apply: [enrollmentId: string, note: string]
}>()

const { handleSubmit, resetForm } = useForm<StudentScoreNoteValues>({
  validationSchema: toTypedSchema(studentScoreNoteSchema),
  initialValues: {
    note: '',
  },
})

watch(
  () => [props.open, props.student] as const,
  ([isOpen, target]) => {
    if (isOpen) {
      resetForm({
        values: {
          note: target?.note ?? '',
        },
      })
    }
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  if (!props.student) return
  emit('apply', props.student.enrollmentId, values.note)
  emit('update:open', false)
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="student ? `Catatan ${student.studentName}` : 'Catatan'"
    description="Tambah atau ubah catatan untuk siswa ini."
    submit-label="Terapkan"
    @update:open="emit('update:open', $event)"
    @open-auto-focus.prevent
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField, value }"
      name="note"
      label="Catatan"
    >
      <div class="content-start space-y-1.5">
        <FormControl>
          <Textarea
            v-bind="componentField"
            rows="4"
            maxlength="500"
          />
        </FormControl>
        <p class="text-right text-control text-muted-foreground">
          {{ String(value ?? '').length }}/500
        </p>
      </div>
    </FloatingField>
  </FormDialog>
</template>
