<script setup lang="ts">
import { toRef } from 'vue'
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
  FormDescription,
  FormField,
  FormItem,
  FormLabel,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Switch } from '@mts241alikhlash/ui/switch'
import { COMPONENT_TYPE_LABEL, DRIVER_LABEL } from '../../shared/labels'
import { useSalaryComponentForm } from '../composables/useSalaryComponentForm'
import type {
  CreateSalaryComponentInput,
  SalaryComponent,
  UpdateSalaryComponentInput,
} from '../types'

const props = defineProps<{
  open: boolean
  initialData: SalaryComponent | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateSalaryComponentInput & UpdateSalaryComponentInput]
}>()

const form = useSalaryComponentForm({
  open: toRef(props, 'open'),
  initialData: toRef(props, 'initialData'),
  onSubmit: (payload) => emit('submit', payload),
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
          {{
            form.isEdit.value ? 'Ubah Komponen Gaji' : 'Tambah Komponen Gaji'
          }}
        </DialogTitle>
        <DialogDescription>
          Atur kode, jenis, dan dasar perhitungan komponen gaji.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="form.submit"
      >
        <DialogBody class="space-y-4">
          <FloatingField
            v-slot="{ componentField }"
            name="code"
            label="Kode"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="form.isEdit.value || isSaving"
              />
            </FormControl>
            <FormDescription v-if="form.isEdit.value">
              Kode tidak dapat diubah setelah dibuat.
            </FormDescription>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="name"
            label="Nama"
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
            name="type"
            label="Jenis"
            required
          >
            <Select
              :model-value="String(value ?? '')"
              :disabled="isSaving"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih jenis komponen" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="(label, key) in COMPONENT_TYPE_LABEL"
                  :key="key"
                  :value="key"
                >
                  {{ label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <FloatingField
            v-if="form.canBeDriven.value"
            v-slot="{ value, handleChange }"
            name="driver"
            label="Dasar Perhitungan"
          >
            <Select
              :model-value="value ? String(value) : '__NONE__'"
              :disabled="isSaving"
              @update:model-value="
                handleChange($event === '__NONE__' ? undefined : $event)
              "
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih dasar perhitungan" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-if="form.values.type === 'DEDUCTION'"
                  value="__NONE__"
                >
                  Tanpa dasar (nominal tetap)
                </SelectItem>
                <SelectItem
                  v-for="(label, key) in DRIVER_LABEL"
                  :key="key"
                  :value="key"
                >
                  {{ label }}
                </SelectItem>
              </SelectContent>
            </Select>
            <FormDescription>
              Nilainya nanti diisi sebagai tarif per satuan, bukan nominal
              tetap.
            </FormDescription>
          </FloatingField>

          <FormField
            v-if="form.isEdit.value"
            v-slot="{ rawValue, handleChange }"
            name="isActive"
          >
            <FormItem
              class="flex select-none items-center justify-between rounded-lg border p-3"
            >
              <FormLabel class="cursor-pointer font-medium">Aktif</FormLabel>
              <FormControl>
                <Switch
                  :model-value="Boolean(rawValue)"
                  @update:model-value="handleChange"
                />
              </FormControl>
            </FormItem>
          </FormField>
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
