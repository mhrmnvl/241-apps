<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import {
  cocurricularActivitySchema,
  type CocurricularActivityValues,
} from '../schemas/cocurricularActivitySchema'
import type { CocurricularActivity, CocurricularDimension } from '../types'

const props = defineProps<{
  open: boolean
  activity: CocurricularActivity | null
  dimensions: CocurricularDimension[]
  saving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [values: CocurricularActivityValues]
}>()

const { handleSubmit, resetForm } = useForm<CocurricularActivityValues>({
  validationSchema: toTypedSchema(cocurricularActivitySchema),
  initialValues: { dimension: '', description: '' },
})

watch(
  () => [props.open, props.activity] as const,
  ([isOpen, activity]) => {
    if (isOpen) {
      resetForm({
        values: {
          dimension: activity?.dimension ?? '',
          description: activity?.description ?? '',
        },
      })
    }
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => emit('submit', values))
</script>

<template>
  <FormDialog
    :open="open"
    :title="activity ? 'Ubah Kegiatan' : 'Tambah Kegiatan'"
    description="Isi dimensi dan deskripsi kegiatan kokurikuler."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="saving"
    @update:open="emit('update:open', $event)"
    @open-auto-focus.prevent
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ value, handleChange }"
      name="dimension"
      label="DPL/Panca Cinta"
      required
    >
      <div class="content-start">
        <Select
          :model-value="value || undefined"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="d in dimensions"
              :key="d.label"
              :value="d.label"
            >
              {{ d.group }} - {{ d.label }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </FloatingField>
    <FloatingField
      v-slot="{ componentField, value }"
      name="description"
      label="Deskripsi"
      required
    >
      <div class="content-start space-y-1.5">
        <FormControl>
          <Textarea
            v-bind="componentField"
            rows="4"
            maxlength="255"
          />
        </FormControl>
        <p class="text-right text-control text-muted-foreground">
          {{ String(value ?? '').length }}/255
        </p>
      </div>
    </FloatingField>
  </FormDialog>
</template>
