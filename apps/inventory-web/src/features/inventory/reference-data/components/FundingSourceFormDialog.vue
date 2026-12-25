<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { computed, watch } from 'vue'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import {
  buildFundingSourceCreatePayload,
  buildFundingSourceUpdatePayload,
  fundingSourceFormSchema,
} from '../schemas/referenceSchemas'
import type {
  CreateFundingSourceInput,
  InventoryFundingSource,
  UpdateFundingSourceInput,
} from '../types'

const props = defineProps<{
  open: boolean
  item: InventoryFundingSource | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateFundingSourceInput]
  update: [payload: { id: string; data: UpdateFundingSourceInput }]
}>()

const isEdit = computed(() => props.item !== null)

const { handleSubmit, resetForm } = useForm({
  validationSchema: fundingSourceFormSchema,
  initialValues: {
    code: '',
    name: '',
    description: '',
  },
})

watch(
  () => [props.open, props.item] as const,
  ([isOpen, item]) => {
    if (!isOpen) return
    resetForm({
      values: {
        code: item?.code ?? '',
        name: item?.name ?? '',
        description: item?.description ?? '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  if (props.item) {
    emit('update', {
      id: props.item.id,
      data: buildFundingSourceUpdatePayload(values),
    })
    return
  }
  emit('create', buildFundingSourceCreatePayload(values))
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="isEdit ? 'Ubah Sumber Dana' : 'Tambah Sumber Dana'"
    description="Isi data sumber dana pembelian aset."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="isSaving"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="code"
      label="Kode Sumber Dana"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="isSaving || isEdit"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama Sumber Dana"
      required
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
      name="description"
      label="Keterangan / Deskripsi"
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="3"
          :disabled="isSaving"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
