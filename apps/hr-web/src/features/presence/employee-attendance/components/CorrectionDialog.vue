<script setup lang="ts">
import { toTimeInput } from '@mts241alikhlash/web-shared/utils/format'
import { watch } from 'vue'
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
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { DAY_STATUS_LABEL } from '../labels'
import {
  buildCorrectionPayload,
  correctionTypedSchema,
} from '../schemas/attendanceSchemas'
import type {
  DailyPresenceItem,
  PresenceDayStatus,
  UpdateDailyPresenceInput,
} from '../types'

const props = defineProps<{
  open: boolean
  record: DailyPresenceItem | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; body: UpdateDailyPresenceInput }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: correctionTypedSchema,
  initialValues: {
    checkInAt: '',
    checkOutAt: '',
    status: 'PRESENT' as PresenceDayStatus,
    note: '',
    reason: '',
  },
})

watch(
  () => [props.open, props.record] as const,
  ([isOpen, rec]) => {
    if (!isOpen || !rec) return
    resetForm({
      values: {
        checkInAt: toTimeInput(rec.checkInAt),
        checkOutAt: toTimeInput(rec.checkOutAt),
        status: rec.status,
        note: rec.note ?? '',
        reason: '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  if (!props.record) return
  emit('submit', {
    id: props.record.id,
    body: buildCorrectionPayload(props.record, values),
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Koreksi Kehadiran</DialogTitle>
        <DialogDescription>
          {{ record?.holder.displayName ?? '-' }} · {{ record?.date ?? '' }}
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <div class="grid grid-cols-2 gap-4">
            <FloatingField
              v-slot="{ componentField }"
              name="checkInAt"
              label="Jam Masuk (WIB)"
              always-float
            >
              <FormControl>
                <Input
                  type="time"
                  v-bind="componentField"
                  :disabled="isSaving"
                />
              </FormControl>
            </FloatingField>

            <FloatingField
              v-slot="{ componentField }"
              name="checkOutAt"
              label="Jam Pulang (WIB)"
              always-float
            >
              <FormControl>
                <Input
                  type="time"
                  v-bind="componentField"
                  :disabled="isSaving"
                />
              </FormControl>
            </FloatingField>
          </div>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="status"
            label="Status"
            required
          >
            <Select
              :model-value="String(value ?? 'PRESENT')"
              :disabled="isSaving"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih status" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="(label, key) in DAY_STATUS_LABEL"
                  :key="key"
                  :value="key"
                >
                  {{ label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="note"
            label="Catatan"
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="isSaving"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="reason"
            label="Alasan koreksi"
            required
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                rows="2"
                class="resize-none"
                :disabled="isSaving"
              />
            </FormControl>
          </FloatingField>
        </DialogBody>

        <DialogFooter standard>
          <Button
            type="button"
            variant="outline"
            :disabled="isSaving"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="isSaving"
          >
            Simpan
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
