<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { computed, watch } from 'vue'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useAllPositionCategories } from '../../position-category/composables/usePositionCategories'
import { positionFormTypedSchema } from '../schemas/positionSchema'
import type { CreatePositionInput, Position } from '../types'

const props = defineProps<{
  open: boolean
  initialData: Position | null
  isSaving: boolean
  errorMessage: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreatePositionInput]
}>()

const isEdit = computed(() => props.initialData !== null)
const categoriesQuery = useAllPositionCategories()
const categories = computed(() => categoriesQuery.data.value ?? [])

const { handleSubmit, resetForm } = useForm({
  validationSchema: positionFormTypedSchema,
  initialValues: {
    name: '',
    categoryId: '',
    isActive: true,
  },
})

watch(
  () => [props.open, props.initialData] as const,
  ([isOpen, item]) => {
    if (!isOpen) return
    resetForm({
      values: {
        name: item?.name ?? '',
        categoryId: item?.category?.id ?? '',
        isActive: item?.isActive ?? true,
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  emit('submit', {
    name: values.name.trim(),
    categoryId: values.categoryId,
    isActive: values.isActive,
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="`${isEdit ? 'Edit' : 'Tambah'} Jabatan`"
    description="Isi detail jabatan pegawai."
    :submit-label="isEdit ? 'Simpan' : 'Tambah'"
    submitting-label="Menyimpan..."
    :submitting="isSaving"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama Jabatan"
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
      v-slot="{ value, handleChange }"
      name="categoryId"
      label="Kategori Jabatan"
      required
    >
      <Select
        :model-value="String(value ?? '')"
        :disabled="isSaving"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih kategori" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="cat in categories"
            :key="cat.id"
            :value="cat.id"
          >
            {{ cat.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ rawValue, handleChange }"
      name="isActive"
      label="Status"
      always-float
    >
      <Select
        :model-value="String(rawValue ?? true)"
        :disabled="isSaving"
        @update:model-value="handleChange($event === 'true')"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih status" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem value="true">Aktif</SelectItem>
          <SelectItem value="false">Tidak Aktif</SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>
  </FormDialog>
</template>
