<script setup lang="ts">
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { FormControl, toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { computed, watch } from 'vue'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import { documentTypeSchema } from '../schemas/documentTypeSchema'
import type { DocumentTypeDto, DocumentTypeFormPayload } from '../types'

const props = defineProps<{
  open: boolean
  documentType: DocumentTypeDto | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [payload: DocumentTypeFormPayload]
}>()

const isEdit = computed(() => Boolean(props.documentType))

const { values, handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(documentTypeSchema),
  initialValues: {
    name: '',
    requirement: 'REQUIRED' as const,
    lateDueMonths: null as number | null,
    isActive: true,
  },
})

watch(
  () => [props.open, props.documentType] as const,
  ([isOpen, current]) => {
    if (!isOpen) return
    resetForm({
      values: {
        name: current?.name ?? '',
        requirement: current?.requirement ?? 'REQUIRED',
        lateDueMonths: current?.lateDueMonths ?? null,
        isActive: current?.isActive ?? true,
      },
    })
  },
  { immediate: true },
)

function toStr(val: string | number | null | undefined): string {
  return val == null ? '' : String(val)
}

const onSubmit = handleSubmit((parsed) => {
  emit('save', {
    name: parsed.name.trim(),
    requirement: parsed.requirement,
    lateDueMonths: parsed.lateDueMonths,
    isActive: parsed.isActive,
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
        <DialogTitle>
          {{ isEdit ? 'Ubah Jenis Berkas' : 'Tambah Jenis Berkas' }}
        </DialogTitle>
        <DialogDescription>
          Berkas yang diunggah pendaftar saat mengisi formulir.
        </DialogDescription>
      </DialogHeader>
      <div class="min-h-0 flex-1 overflow-y-auto">
        <form
          id="document-type-form"
          class="dialog-body space-y-2"
          @submit.prevent="onSubmit"
        >
          <AdmissionField
            v-slot="{ componentField }"
            name="name"
            label="Nama Jenis Berkas"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                maxlength="100"
                :disabled="isSaving"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ value, handleChange }"
            name="requirement"
            label="Sifat Berkas"
            required
          >
            <Select
              :model-value="toStr(value)"
              :disabled="isSaving"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem value="REQUIRED">Wajib</SelectItem>
                <SelectItem value="LATER">Susulan</SelectItem>
                <SelectItem value="OPTIONAL">Opsional</SelectItem>
              </SelectContent>
            </Select>
          </AdmissionField>

          <AdmissionField
            v-if="values.requirement === 'LATER'"
            v-slot="{ value, setValue }"
            name="lateDueMonths"
            label="Batas sejak awal tahun ajaran"
            required
          >
            <FormControl>
              <FormattedNumberInput
                name="lateDueMonths"
                :model-value="toStr(value)"
                suffix=" bulan"
                numeric
                :max-digits="2"
                :disabled="isSaving"
                @update:model-value="setValue"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ rawValue, handleChange }"
            name="isActive"
            label="Status"
            required
          >
            <Select
              :model-value="String(rawValue === true)"
              :disabled="isSaving"
              @update:model-value="handleChange($event === 'true')"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem value="true">Aktif</SelectItem>
                <SelectItem value="false">Nonaktif</SelectItem>
              </SelectContent>
            </Select>
          </AdmissionField>

          <p
            v-if="documentType && documentType.documentCount > 0"
            class="text-xs text-muted-foreground"
          >
            Sudah diunggah {{ documentType.documentCount }} kali. Nonaktifkan
            bila tidak dipakai lagi; berkas lama tetap tersimpan.
          </p>
        </form>
      </div>
      <DialogFooter
        standard
        class="justify-between"
      >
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
          form="document-type-form"
          :disabled="isSaving"
        >
          {{ isSaving ? 'Menyimpan…' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
