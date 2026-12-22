<script setup lang="ts">
import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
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
import { defaultPreviousPeriod } from '@/shared/period'
import { createPayrollRunTypedSchema } from '../schemas/payrollRunSchema'
import type { CreatePayrollRunInput } from '../types'

const props = defineProps<{
  open: boolean
  isWorking: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreatePayrollRunInput]
}>()

const defaultPeriod = defaultPreviousPeriod()
const YEAR_OPTIONS = Array.from(
  { length: 5 },
  (_, index) => defaultPeriod.year - 2 + index,
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: createPayrollRunTypedSchema,
  initialValues: {
    year: defaultPeriod.year,
    month: defaultPeriod.month,
    kind: 'ORIGINAL' as const,
    note: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    const next = defaultPreviousPeriod()
    resetForm({
      values: {
        year: next.year,
        month: next.month,
        kind: 'ORIGINAL',
        note: '',
      },
    })
  },
)

const onSubmit = handleSubmit((values) => {
  emit('submit', {
    year: values.year,
    month: values.month,
    kind: values.kind,
    note: values.note || undefined,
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
        <DialogTitle>Hitung Penggajian Bulanan</DialogTitle>
        <DialogDescription>
          Pilih periode bulan dan jenis perhitungan gaji.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <div class="grid grid-cols-2 gap-3">
            <FloatingField
              v-slot="{ value, handleChange }"
              name="year"
              label="Tahun"
              required
            >
              <Select
                :model-value="String(value ?? defaultPeriod.year)"
                :disabled="isWorking"
                @update:model-value="handleChange(Number($event))"
              >
                <FormControl>
                  <SelectTrigger class="w-full">
                    <SelectValue placeholder="Tahun" />
                  </SelectTrigger>
                </FormControl>
                <SelectContent>
                  <SelectItem
                    v-for="y in YEAR_OPTIONS"
                    :key="y"
                    :value="String(y)"
                  >
                    {{ y }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </FloatingField>

            <FloatingField
              v-slot="{ value, handleChange }"
              name="month"
              label="Bulan"
              required
            >
              <Select
                :model-value="String(value ?? defaultPeriod.month)"
                :disabled="isWorking"
                @update:model-value="handleChange(Number($event))"
              >
                <FormControl>
                  <SelectTrigger class="w-full">
                    <SelectValue placeholder="Bulan" />
                  </SelectTrigger>
                </FormControl>
                <SelectContent>
                  <SelectItem
                    v-for="(name, index) in MONTH_NAMES"
                    :key="name"
                    :value="String(index + 1)"
                  >
                    {{ name }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </FloatingField>
          </div>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="kind"
            label="Jenis Perhitungan"
            required
          >
            <Select
              :model-value="String(value ?? 'ORIGINAL')"
              :disabled="isWorking"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih jenis" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem value="ORIGINAL">Utama</SelectItem>
                <SelectItem value="ADJUSTMENT">Penyesuaian</SelectItem>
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
                :disabled="isWorking"
              />
            </FormControl>
          </FloatingField>
        </DialogBody>

        <DialogFooter standard>
          <Button
            type="button"
            variant="outline"
            :disabled="isWorking"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="isWorking"
          >
            Hitung
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
