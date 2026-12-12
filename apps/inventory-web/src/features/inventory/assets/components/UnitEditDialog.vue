<script setup lang="ts">
import { computed, watch } from 'vue'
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
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { InventoryMetadata } from '../../reference-data/types'
import { filterAssignableStatuses, isUnitLocked } from '../logic/unitHelpers'
import { buildUnitUpdatePayload, unitEditSchema } from '../schemas/assetSchemas'
import type { InventoryAssetUnit, UpdateUnitInput } from '../types'

const props = defineProps<{
  open: boolean
  unit: InventoryAssetUnit | null
  metadata: InventoryMetadata
  isSaving: boolean
  metadataError?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [payload: { unitId: string; data: UpdateUnitInput }]
}>()

const statusLocked = computed(() =>
  props.unit ? isUnitLocked(props.unit, props.metadata.statuses) : false,
)

const formDisabled = computed(
  () => props.isSaving || Boolean(props.metadataError),
)

const selectFields = computed(() => [
  {
    name: 'conditionId',
    label: 'Kondisi',
    placeholder: 'Pilih kondisi',
    disabled: formDisabled.value,
    options: props.metadata.conditions,
  },
  {
    name: 'statusId',
    label: 'Status',
    placeholder: 'Pilih status',
    disabled: formDisabled.value || statusLocked.value,
    options: statusLocked.value
      ? props.metadata.statuses
      : filterAssignableStatuses(props.metadata.statuses),
  },
  {
    name: 'locationId',
    label: 'Lokasi',
    placeholder: 'Pilih lokasi',
    disabled: formDisabled.value,
    options: props.metadata.locations,
  },
])

const { handleSubmit, resetForm } = useForm({
  validationSchema: unitEditSchema,
  initialValues: {
    conditionId: '',
    statusId: '',
    locationId: '',
    barcode: '',
    notes: '',
  },
})

watch(
  () => [props.open, props.unit] as const,
  ([isOpen, unit]) => {
    if (!isOpen || !unit) return
    resetForm({
      values: {
        conditionId: unit.conditionId,
        statusId: unit.statusId,
        locationId: unit.locationId,
        barcode: unit.barcode ?? '',
        notes: unit.notes ?? '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  if (!props.unit) return
  emit('save', {
    unitId: props.unit.id,
    data: buildUnitUpdatePayload(values, statusLocked.value),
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
        <DialogTitle>Ubah Unit {{ unit?.unitNumber }}</DialogTitle>
        <DialogDescription>
          Sesuaikan kondisi, status, lokasi, atau catatan unit aset.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="metadataError"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ metadataError }}</AlertDescription>
          </Alert>

          <FloatingField
            v-for="field in selectFields"
            :key="field.name"
            v-slot="{ value, handleChange }"
            :name="field.name"
            :label="field.label"
            required
          >
            <Select
              :model-value="String(value ?? '')"
              :disabled="field.disabled"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue :placeholder="field.placeholder" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="option in field.options"
                  :key="option.id"
                  :value="option.id"
                >
                  {{ option.name }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <p
            v-if="statusLocked"
            class="text-xs text-muted-foreground"
          >
            Status unit terkunci karena sedang dalam proses peminjaman aktif.
          </p>

          <FloatingField
            v-slot="{ componentField }"
            name="barcode"
            label="Barcode"
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="formDisabled"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="notes"
            label="Catatan"
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                rows="3"
                :disabled="formDisabled"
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
            :disabled="formDisabled"
          >
            {{ isSaving ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
