<script setup lang="ts">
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
import { registerDeviceTypedSchema } from '../schemas/deviceSchema'
import type { CreateDeviceInput } from '../types'

const props = defineProps<{
  open: boolean
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateDeviceInput]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: registerDeviceTypedSchema,
  initialValues: { name: '', location: '' },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) resetForm()
  },
)

const onSubmit = handleSubmit((values) => {
  emit('submit', {
    name: values.name,
    location: values.location || undefined,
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
        <DialogTitle>Daftarkan Perangkat Gerbang</DialogTitle>
        <DialogDescription>
          Tambahkan perangkat gerbang baru untuk menghasilkan token pairing
          kiosk.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <FloatingField
            v-slot="{ componentField }"
            name="name"
            label="Nama Gerbang"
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
            name="location"
            label="Lokasi"
          >
            <FormControl>
              <Input
                v-bind="componentField"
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
            :disabled="isSaving"
          >
            Simpan
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
