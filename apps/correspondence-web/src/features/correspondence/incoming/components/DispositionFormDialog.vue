<script setup lang="ts">
import { computed, watch } from 'vue'
import { DatePicker, FormDialog } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  FloatingField,
  FloatingLabelField,
  FormControl,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { dateInputOrToday } from '@/features/correspondence/outgoing/utils/hijriDate'
import { dispositionFormSchema } from '../schemas/incomingSchemas'
import type {
  CreateDispositionPayload,
  EmployeeLookupItem,
  IncomingLetterDisposition,
  UpdateDispositionPayload,
} from '../types'
import DispositionAssigneePicker from './DispositionAssigneePicker.vue'

const props = defineProps<{
  open: boolean
  editing: IncomingLetterDisposition | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateDispositionPayload]
  update: [payload: { id: string; data: UpdateDispositionPayload }]
}>()

const { handleSubmit, resetForm, values, errors, setFieldValue } = useForm({
  validationSchema: dispositionFormSchema,
  initialValues: {
    isEdit: false,
    assigneeUserId: '',
    assigneeName: '',
    assigneePosition: '',
    instruction: '',
    dueDate: '',
  },
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    resetForm({
      values: {
        isEdit: Boolean(editing),
        assigneeUserId: editing?.assigneeUserId ?? '',
        assigneeName: editing?.assigneeNameSnapshot ?? '',
        assigneePosition: editing?.assigneePositionSnapshot ?? '',
        instruction: editing?.instruction ?? '',
        dueDate: editing?.dueDate ? dateInputOrToday(editing.dueDate) : '',
      },
    })
  },
  { immediate: true },
)

const assigneeError = computed(
  () => errors.value.assigneeUserId ?? errors.value.assigneeName ?? null,
)

function selectEmployee(emp: EmployeeLookupItem): void {
  setFieldValue('assigneeUserId', emp.userId)
  setFieldValue('assigneeName', emp.name)
  setFieldValue('assigneePosition', emp.positions.join(', '))
}

const onSubmit = handleSubmit((form) => {
  const dueDateValue = form.dueDate.trim() || null
  if (props.editing) {
    emit('update', {
      id: props.editing.id,
      data: { instruction: form.instruction.trim(), dueDate: dueDateValue },
    })
    return
  }
  emit('create', {
    assigneeUserId: form.assigneeUserId.trim(),
    assigneeName: form.assigneeName.trim() || null,
    assigneePosition: form.assigneePosition.trim() || null,
    instruction: form.instruction.trim(),
    dueDate: dueDateValue,
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Disposisi' : 'Tambah Disposisi'"
    description="Tetapkan penerima disposisi, instruksi tindak lanjut, dan tenggat waktu opsional."
    data-testid="disposition-form-dialog"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <dl
      v-if="editing"
      class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2 text-control"
    >
      <div>
        <dt class="text-muted-foreground">Penerima</dt>
        <dd class="font-medium text-foreground">
          {{ editing.assigneeNameSnapshot }}
        </dd>
      </div>
      <div v-if="editing.assigneePositionSnapshot">
        <dt class="text-muted-foreground">Jabatan</dt>
        <dd class="font-medium text-foreground">
          {{ editing.assigneePositionSnapshot }}
        </dd>
      </div>
    </dl>

    <DispositionAssigneePicker
      v-else
      :active="open && !editing"
      :selected-user-id="values.assigneeUserId"
      :selected-name="values.assigneeName"
      :selected-position="values.assigneePosition"
      :assignee-error="assigneeError"
      :disabled="submitting"
      @select="selectEmployee"
    />

    <FloatingField
      v-slot="{ componentField }"
      name="instruction"
      label="Instruksi Disposisi"
      required
      always-float
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="3"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>

    <div class="space-y-1">
      <FloatingLabelField
        label="Tenggat Waktu (Opsional)"
        floating
      >
        <DatePicker
          :model-value="values.dueDate"
          allow-future-dates
          :disabled="submitting"
          @update:model-value="setFieldValue('dueDate', $event)"
        />
      </FloatingLabelField>
      <Button
        v-if="values.dueDate"
        type="button"
        variant="ghost"
        size="xs"
        class="ml-auto flex"
        :disabled="submitting"
        @click="setFieldValue('dueDate', '')"
      >
        Hapus Tenggat
      </Button>
    </div>
  </FormDialog>
</template>
