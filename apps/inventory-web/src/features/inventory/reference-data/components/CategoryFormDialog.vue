<script setup lang="ts">
import { computed, watch } from 'vue'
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
  buildCategoryCreatePayload,
  buildCategoryUpdatePayload,
  categoryFormSchema,
} from '../schemas/referenceSchemas'
import type {
  CreateCategoryInput,
  InventoryCategory,
  UpdateCategoryInput,
} from '../types'

const props = defineProps<{
  open: boolean
  item: InventoryCategory | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateCategoryInput]
  update: [payload: { id: string; data: UpdateCategoryInput }]
}>()

const isEdit = computed(() => props.item !== null)

const { handleSubmit, resetForm } = useForm({
  validationSchema: categoryFormSchema,
  initialValues: {
    code: '',
    name: '',
    depreciationRatePercent: 0,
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
        depreciationRatePercent: item?.depreciationRatePercent ?? 0,
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  if (props.item) {
    emit('update', {
      id: props.item.id,
      data: buildCategoryUpdatePayload(values),
    })
    return
  }
  emit('create', buildCategoryCreatePayload(values))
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
          {{ isEdit ? 'Ubah Kategori Aset' : 'Tambah Kategori Aset' }}
        </DialogTitle>
        <DialogDescription>Isi nama kategori aset.</DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <FloatingField
            v-slot="{ componentField }"
            name="code"
            label="Kode Kategori"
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
            label="Nama Kategori"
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
            name="depreciationRatePercent"
            label="Penyusutan Tahunan (%)"
          >
            <FormControl>
              <Input
                v-bind="componentField"
                type="number"
                min="0"
                max="100"
                step="0.01"
                :disabled="isSaving"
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
            :disabled="isSaving"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="isSaving"
          >
            {{ isSaving ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
