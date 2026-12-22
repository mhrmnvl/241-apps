<script setup lang="ts">
import {
  formatTime,
  toTimeInput,
} from '@mts241alikhlash/web-shared/utils/format'
import { watch } from 'vue'
import { TimePicker } from '@mts241alikhlash/ui'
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="md"
      data-testid="gate-pass-return-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>Tandai Santri Kembali</DialogTitle>
        <DialogDescription>
          Konfirmasi jam kedatangan kembali santri ke lingkungan madrasah.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <div
            v-if="gatePass"
            class="rounded-md border bg-muted/30 px-3 py-2 text-sm"
          >
            <p class="font-medium">
              {{ gatePass.studentNameSnapshot }}
              <span
                class="text-xs font-normal text-muted-foreground tabular-nums"
              >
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
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="submitting"
          >
            {{ submitting ? 'Menyimpan...' : 'Simpan Kepulangan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
