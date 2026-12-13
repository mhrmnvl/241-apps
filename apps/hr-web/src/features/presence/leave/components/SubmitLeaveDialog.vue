<script setup lang="ts">
import { computed, watch } from 'vue'
import { DatePicker } from '@mts241alikhlash/ui'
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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { todayJakartaDate } from '@/shared/date'
import type { LeaveType } from '../../leave-type/types'
import { submitLeaveTypedSchema } from '../schemas/leaveSchemas'
import type { CreateLeaveRequestInput } from '../types'

const props = defineProps<{
  open: boolean
  employeeTypes: LeaveType[]
  typesForbidden: boolean
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateLeaveRequestInput]
}>()

const { handleSubmit, resetForm, values } = useForm({
  validationSchema: submitLeaveTypedSchema,
  initialValues: {
    leaveTypeId: '',
    startDate: todayJakartaDate(),
    endDate: todayJakartaDate(),
    reason: '',
  },
})

const selectedType = computed(() =>
  props.employeeTypes.find((t) => t.id === values.leaveTypeId),
)

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    const today = todayJakartaDate()
    resetForm({
      values: {
        leaveTypeId: '',
        startDate: today,
        endDate: today,
        reason: '',
      },
    })
  },
)

const onSubmit = handleSubmit((form) => {
  emit('submit', {
    leaveTypeId: form.leaveTypeId,
    startDate: form.startDate,
    endDate: form.endDate,
    reason: form.reason,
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
        <DialogTitle>Ajukan Izin / Cuti</DialogTitle>
        <DialogDescription>
          Pilih jenis izin/cuti, rentang tanggal, dan tuliskan alasan pengajuan.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="typesForbidden"
            variant="destructive"
          >
            <AlertDescription>
              Daftar jenis izin tidak dapat dimuat karena izin akses
              <code>leave-types.read</code> belum diberikan untuk akun Anda.
            </AlertDescription>
          </Alert>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="leaveTypeId"
            label="Jenis"
            required
          >
            <Select
              :model-value="String(value ?? '')"
              :disabled="isSaving || typesForbidden"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih jenis izin / cuti…" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="type in employeeTypes"
                  :key="type.id"
                  :value="type.id"
                >
                  {{ type.name }}
                </SelectItem>
              </SelectContent>
            </Select>
            <p
              v-if="selectedType?.requiresDocument"
              class="pt-1 text-xs font-medium text-warning"
            >
              Jenis ini memerlukan surat pendukung.
            </p>
          </FloatingField>

          <div class="grid grid-cols-2 gap-4">
            <FloatingField
              v-slot="{ value, handleChange }"
              name="startDate"
              label="Mulai"
              required
              always-float
            >
              <FormControl>
                <DatePicker
                  :model-value="String(value ?? '')"
                  allow-future-dates
                  @update:model-value="handleChange"
                />
              </FormControl>
            </FloatingField>

            <FloatingField
              v-slot="{ value, handleChange }"
              name="endDate"
              label="Sampai"
              required
              always-float
            >
              <FormControl>
                <DatePicker
                  :model-value="String(value ?? '')"
                  allow-future-dates
                  @update:model-value="handleChange"
                />
              </FormControl>
            </FloatingField>
          </div>

          <FloatingField
            v-slot="{ componentField }"
            name="reason"
            label="Alasan"
            required
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                rows="3"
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
            :disabled="isSaving || typesForbidden"
          >
            Kirim
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
