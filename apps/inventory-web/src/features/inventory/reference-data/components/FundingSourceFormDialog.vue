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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{ isEdit ? 'Ubah Sumber Dana' : 'Tambah Sumber Dana' }}
        </DialogTitle>
        <DialogDescription
          >Isi data sumber dana pembelian aset.</DialogDescription
        >
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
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
