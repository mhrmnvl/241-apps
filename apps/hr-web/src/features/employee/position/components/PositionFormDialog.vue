<script setup lang="ts">
import { computed, watch } from 'vue'
import { Loader2 } from '@lucide/vue'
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
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useAllPositionCategories } from '../../position-category/composables/usePositionCategories'
import { NO_OFFICIAL_CODE, OFFICIAL_CODE_LABELS } from '../constants'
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
    code: NO_OFFICIAL_CODE,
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
        code: item?.code ?? NO_OFFICIAL_CODE,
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
    code: values.code === NO_OFFICIAL_CODE ? null : values.code,
    isActive: values.isActive,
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
        <DialogTitle>{{ isEdit ? 'Edit' : 'Tambah' }} Jabatan</DialogTitle>
        <DialogDescription>Isi detail jabatan pegawai.</DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="errorMessage"
            variant="destructive"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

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
            v-slot="{ value, handleChange }"
            name="code"
            label="Jabatan Resmi"
            always-float
          >
            <Select
              :model-value="String(value ?? NO_OFFICIAL_CODE)"
              :disabled="isSaving"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih jabatan resmi" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem :value="NO_OFFICIAL_CODE">Bukan</SelectItem>
                <SelectItem
                  v-for="(label, code) in OFFICIAL_CODE_LABELS"
                  :key="code"
                  :value="code"
                >
                  {{ label }}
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
        </DialogBody>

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
            :disabled="isSaving"
          >
            <Loader2
              v-if="isSaving"
              class="size-4 animate-spin"
            />
            {{ isEdit ? 'Simpan' : 'Tambah' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
