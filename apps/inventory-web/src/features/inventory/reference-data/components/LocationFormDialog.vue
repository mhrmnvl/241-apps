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
  buildLocationCreatePayload,
  buildLocationUpdatePayload,
  locationFormSchema,
} from '../schemas/referenceSchemas'
import type {
  CreateLocationInput,
  InventoryLocation,
  UpdateLocationInput,
} from '../types'

const props = defineProps<{
  open: boolean
  item: InventoryLocation | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateLocationInput]
  update: [payload: { id: string; data: UpdateLocationInput }]
}>()

const isEdit = computed(() => props.item !== null)

const { handleSubmit, resetForm } = useForm({
  validationSchema: locationFormSchema,
  initialValues: {
    code: '',
    name: '',
    building: '',
    room: '',
    rack: '',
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
        building: item?.building ?? '',
        room: item?.room ?? '',
        rack: item?.rack ?? '',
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
      data: buildLocationUpdatePayload(values),
    })
    return
  }
  emit('create', buildLocationCreatePayload(values))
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
          {{ isEdit ? 'Ubah Lokasi' : 'Tambah Lokasi' }}
        </DialogTitle>
        <DialogDescription>Isi data lokasi penempatan aset.</DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <FloatingField
            v-slot="{ componentField }"
            name="code"
            label="Kode Lokasi"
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
            label="Nama Lokasi"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="isSaving"
              />
            </FormControl>
          </FloatingField>

          <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <FloatingField
              v-slot="{ componentField }"
              name="building"
              label="Gedung"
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
              name="room"
              label="Ruangan"
            >
              <FormControl>
                <Input
                  v-bind="componentField"
                  :disabled="isSaving"
                />
              </FormControl>
            </FloatingField>
          </div>

          <FloatingField
            v-slot="{ componentField }"
            name="rack"
            label="Rak (Opsional)"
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
