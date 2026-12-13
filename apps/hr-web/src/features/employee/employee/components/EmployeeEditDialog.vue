<script setup lang="ts">
import { computed, toRef } from 'vue'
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
import {
  FloatingField,
  FloatingLabelField,
  FormControl,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useEmployeeEditForm } from '../composables/useEmployeeEditForm'
import type { Employee, UpdateEmployeeInput } from '../types'
import { positionCategoryLabel } from '../utils'
import EmployeeEditConfirmDialog from './EmployeeEditConfirmDialog.vue'

const props = defineProps<{
  open: boolean
  editData: Employee | null
  isSaving: boolean
  formError: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [
    payload: {
      id: string
      data: UpdateEmployeeInput
      positionChange: {
        employeeId: string
        positionId: string
        oldPositionLinkId: string | null
      } | null
    },
  ]
}>()

const openModel = computed({
  get: () => props.open,
  set: (value: boolean) => emit('update:open', value),
})

const dialog = useEmployeeEditForm({
  open: openModel,
  editData: toRef(props, 'editData'),
  onSave: (payload) => emit('save', payload),
})
</script>

<template>
  <Dialog v-model:open="openModel">
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Edit Data Pegawai</DialogTitle>
        <DialogDescription>
          Perbarui informasi kepegawaian dan jabatan utama pegawai.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="dialog.requestConfirm"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="formError"
            variant="destructive"
          >
            <AlertDescription>{{ formError }}</AlertDescription>
          </Alert>

          <div class="grid gap-4 md:grid-cols-2">
            <FloatingField
              v-slot="{ componentField }"
              name="nip"
              label="NIP"
            >
              <FormControl>
                <Input
                  maxlength="20"
                  v-bind="componentField"
                />
              </FormControl>
            </FloatingField>

            <FloatingField
              v-slot="{ componentField }"
              name="nuptk"
              label="NUPTK"
            >
              <FormControl>
                <Input
                  maxlength="20"
                  v-bind="componentField"
                />
              </FormControl>
            </FloatingField>

            <FloatingLabelField
              label="Kategori (filter)"
              for="employee-edit-category-filter"
              floating
            >
              <Select
                :model-value="dialog.kategori.value"
                @update:model-value="
                  (v) => dialog.setCategory(typeof v === 'string' ? v : '')
                "
              >
                <SelectTrigger
                  id="employee-edit-category-filter"
                  class="w-full"
                >
                  <SelectValue placeholder="Semua kategori" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem
                    v-for="cat in dialog.categoryOptions.value"
                    :key="cat.id"
                    :value="cat.id"
                  >
                    {{ positionCategoryLabel(cat.code, cat.name) }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </FloatingLabelField>

            <FloatingField
              v-slot="{ value, handleChange }"
              name="positionId"
              label="Jabatan Utama"
            >
              <Select
                :model-value="String(value ?? '')"
                @update:model-value="handleChange"
              >
                <FormControl>
                  <SelectTrigger class="w-full">
                    <SelectValue placeholder="Pilih jabatan..." />
                  </SelectTrigger>
                </FormControl>
                <SelectContent>
                  <SelectItem
                    v-for="pos in dialog.filteredPositions.value"
                    :key="pos.id"
                    :value="pos.id"
                  >
                    {{ pos.name }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </FloatingField>

            <FloatingField
              v-slot="{ value, handleChange }"
              name="employmentTypeId"
              label="Status Kepegawaian"
              required
            >
              <Select
                :model-value="String(value ?? '')"
                @update:model-value="handleChange"
              >
                <FormControl>
                  <SelectTrigger class="w-full">
                    <SelectValue placeholder="Pilih status saat ini" />
                  </SelectTrigger>
                </FormControl>
                <SelectContent>
                  <SelectItem
                    v-for="et in dialog.employmentTypes.value"
                    :key="et.id"
                    :value="et.id"
                  >
                    {{ et.name }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </FloatingField>
          </div>
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="isSaving"
            @click="openModel = false"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="isSaving"
          >
            {{ isSaving ? 'Menyimpan...' : 'Simpan Perubahan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>

  <EmployeeEditConfirmDialog
    v-model:open="dialog.showConfirmAlert.value"
    @confirm="dialog.confirmSave"
  />
</template>
