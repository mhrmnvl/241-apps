<script setup lang="ts">
import {
  formatTime,
  toTimeInput,
} from '@mts241alikhlash/web-shared/utils/format'
import { watch } from 'vue'
import { FormDialog, TimePicker } from '@mts241alikhlash/ui'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import {
  gatePassReturnSchema,
  toReturnGatePassInput,
} from '../schemas/gatePassSchema'
import type { GatePass, UpdateGatePassInput } from '../types'

const props = defineProps<{
  open: boolean
  gatePass: GatePass | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; data: UpdateGatePassInput }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: gatePassReturnSchema,
  initialValues: {
    actualReturnTime: toTimeInput(new Date()),
    notes: '',
  },
})

watch(
  () => [props.open, props.gatePass] as const,
  ([isOpen, gatePass]) => {
    if (!isOpen) return
    resetForm({
      values: {
        actualReturnTime: toTimeInput(new Date()),
        notes: gatePass?.notes ?? '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (!props.gatePass) return
  emit('submit', {
    id: props.gatePass.id,
    data: toReturnGatePassInput(form),
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Tandai Santri Kembali"
    description="Konfirmasi jam kedatangan kembali santri ke lingkungan madrasah."
    data-testid="gate-pass-return-dialog"
    submit-label="Simpan Kepulangan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <div
      v-if="gatePass"
      class="rounded-md border bg-muted/30 px-3 py-2 text-sm"
    >
      <p class="font-medium">
        {{ gatePass.studentNameSnapshot }}
        <span class="text-xs font-normal text-muted-foreground tabular-nums">
          · {{ gatePass.passNumber }}
        </span>
      </p>
      <p class="text-xs text-muted-foreground tabular-nums">
        Jam keluar: {{ formatTime(gatePass.departureTime) }} WIB
        {{
          gatePass.expectedReturnTime
            ? `· Perkiraan kembali: ${formatTime(gatePass.expectedReturnTime)} WIB`
            : ''
        }}
      </p>
    </div>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="actualReturnTime"
      label="Jam Kembali Aktual"
      always-float
      required
    >
      <FormControl>
        <TimePicker
          :model-value="typeof value === 'string' ? value : ''"
          :disabled="submitting"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="notes"
      label="Catatan Kepulangan"
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          name="notes"
          rows="2"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
