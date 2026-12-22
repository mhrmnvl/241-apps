<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import {
  AppCombobox,
  DatePicker,
  type ComboboxOption,
} from '@mts241alikhlash/ui'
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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useEmployeeLookup } from '@/features/lookup/composables/useLookups'
import { assignWorkPatternTypedSchema } from '../schemas/workPatternSchemas'
import type { CreateWorkPatternAssignmentInput, WorkPattern } from '../types'

const props = defineProps<{
  open: boolean
  patterns: WorkPattern[]
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateWorkPatternAssignmentInput]
}>()

const employeesQuery = useEmployeeLookup(() => props.open)
const employeeOptions = computed<ComboboxOption[]>(() =>
  (employeesQuery.data.value ?? []).map((e) => ({
    value: e.userId,
    label: `${e.name} (${e.username})`,
  })),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: assignWorkPatternTypedSchema,
  initialValues: {
    userId: '',
    workPatternId: '',
    effectiveFrom: todayWib(),
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({
      values: {
        userId: '',
        workPatternId: '',
        effectiveFrom: todayWib(),
      },
    })
  },
)

const onSubmit = handleSubmit((values) => {
  emit('submit', values)
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Tetapkan Pola Kerja Pegawai</DialogTitle>
        <DialogDescription>
          Pilih pegawai, pola kerja, dan tanggal mulai berlaku.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <FloatingField
            v-slot="{ value, handleChange }"
            name="userId"
            label="Pegawai"
            required
            always-float
          >
            <FormControl>
              <AppCombobox
                :model-value="String(value ?? '')"
                :options="employeeOptions"
                placeholder="Pilih pegawai"
                search-placeholder="Cari nama pegawai..."
                empty-text="Pegawai tidak ditemukan."
                :disabled="employeesQuery.isPending.value || isSaving"
                @update:model-value="handleChange"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="workPatternId"
            label="Pola Kerja"
            required
          >
            <Select
              :model-value="String(value ?? '')"
              :disabled="isSaving"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih pola kerja" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="pattern in patterns"
                  :key="pattern.id"
                  :value="pattern.id"
                >
                  {{ pattern.name }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <FloatingField
            v-slot="{ value, handleChange }"
            name="effectiveFrom"
            label="Berlaku Mulai"
            required
            always-float
          >
            <FormControl>
              <DatePicker
                :model-value="String(value ?? '')"
                allow-future-dates
                @update:model-value="handleChange"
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
