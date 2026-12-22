<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { DatePicker } from '@mts241alikhlash/ui'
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
  useForm,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { SalaryComponent } from '../../component/types'
import { DRIVER_LABEL } from '../../shared/labels'
import {
  buildSalaryAssignmentPayload,
  salaryAssignmentTypedSchema,
} from '../schemas/salaryAssignmentSchema'
import type { CreateSalaryAssignmentInput } from '../types'

const props = defineProps<{
  open: boolean
  userId: string
  components: SalaryComponent[]
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateSalaryAssignmentInput]
}>()

const { handleSubmit, resetForm, values } = useForm({
  validationSchema: salaryAssignmentTypedSchema,
  initialValues: {
    componentId: '',
    value: '',
    effectiveFrom: todayWib(),
  },
})

const activeComponents = computed(() =>
  props.components.filter((component) => component.isActive),
)

const selected = computed(() =>
  activeComponents.value.find(
    (component) => component.id === values.componentId,
  ),
)

const isDriven = computed(() => Boolean(selected.value?.driver))

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({
      values: {
        componentId: '',
        value: '',
        effectiveFrom: todayWib(),
      },
    })
  },
)

const onSubmit = handleSubmit((form) => {
  if (!props.userId) return
  emit(
    'submit',
    buildSalaryAssignmentPayload(props.userId, form, isDriven.value),
  )
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Tetapkan Gaji Pegawai</DialogTitle>
        <DialogDescription>
          Pilih komponen gaji, nominal Rupiah bulat, dan tanggal berlaku.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <FloatingField
            v-slot="{ value, handleChange }"
            name="componentId"
            label="Komponen Gaji"
            required
          >
            <Select
              :model-value="String(value ?? '')"
              :disabled="isSaving"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih komponen gaji" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="component in activeComponents"
                  :key="component.id"
                  :value="component.id"
                >
                  {{ component.name }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="value"
            :label="isDriven ? 'Tarif per Satuan (Rp)' : 'Nominal (Rp)'"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                inputmode="numeric"
                :disabled="isSaving"
              />
            </FormControl>
            <FormDescription v-if="isDriven && selected?.driver">
              Dikalikan {{ DRIVER_LABEL[selected.driver].toLowerCase() }} pada
              bulan yang dihitung.
            </FormDescription>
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
                placeholder="Pilih tanggal berlaku"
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
            :disabled="isSaving || !userId"
          >
            Simpan
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
