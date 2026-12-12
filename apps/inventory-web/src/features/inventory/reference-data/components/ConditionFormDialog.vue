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
import {
  FloatingField,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Switch } from '@mts241alikhlash/ui/switch'
import {
  buildConditionCreatePayload,
  buildConditionUpdatePayload,
  conditionFormSchema,
} from '../schemas/referenceSchemas'
import type {
  CreateConditionInput,
  InventoryCondition,
  UpdateConditionInput,
} from '../types'

const props = defineProps<{
  open: boolean
  item: InventoryCondition | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateConditionInput]
  update: [payload: { id: string; data: UpdateConditionInput }]
}>()

const isEdit = computed(() => props.item !== null)

const { handleSubmit, resetForm } = useForm({
  validationSchema: conditionFormSchema,
  initialValues: {
    code: '',
    name: '',
    isUsable: true,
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
        isUsable: item?.isUsable ?? true,
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  if (props.item) {
    emit('update', {
      id: props.item.id,
      data: buildConditionUpdatePayload(values),
    })
    return
  }
  emit('create', buildConditionCreatePayload(values))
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
          {{ isEdit ? 'Ubah Kondisi Aset' : 'Tambah Kondisi Aset' }}
        </DialogTitle>
        <DialogDescription>Isi data kelayakan kondisi aset.</DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <FloatingField
            v-slot="{ componentField }"
            name="code"
            label="Kode Kondisi"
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
            label="Nama Kondisi"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="isSaving"
              />
            </FormControl>
          </FloatingField>

          <FormField
            v-slot="{ value, handleChange }"
            name="isUsable"
          >
            <FormItem
              class="flex flex-row items-center justify-between rounded-lg border p-4 shadow-sm"
            >
              <div class="space-y-0.5">
                <FormLabel class="text-sm font-medium">Layak Pakai</FormLabel>
                <p class="text-xs text-muted-foreground">
                  Aktifkan jika aset dengan kondisi ini masih layak digunakan.
                </p>
              </div>
              <FormControl>
                <Switch
                  :model-value="Boolean(value)"
                  :disabled="isSaving"
                  @update:model-value="handleChange"
                />
              </FormControl>
            </FormItem>
          </FormField>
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
