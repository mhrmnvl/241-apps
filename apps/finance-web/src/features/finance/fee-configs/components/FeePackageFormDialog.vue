<script setup lang="ts">
import { useId } from 'vue'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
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
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type {
  CreateFeePackagePayload,
  FeePackageItem,
  FeeTypeItem,
  UpdateFeePackagePayload,
} from '../../shared/types'
import { useFeePackageForm } from '../composables/useFeePackageForm'
import FeePackageItemsEditor from './FeePackageItemsEditor.vue'

const props = defineProps<{
  open: boolean
  feeTypes: FeeTypeItem[]
  editing: FeePackageItem | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateFeePackagePayload]
  update: [payload: { id: string; data: UpdateFeePackagePayload }]
}>()

const switchId = useId()
const {
  values,
  errors,
  setFieldValue,
  itemKeys,
  activeFeeTypeOptions,
  totalAmount,
  addItem,
  removeItem,
  handleSelectFeeType,
  onSubmit,
} = useFeePackageForm(props, {
  onCreate: (payload) => emit('create', payload),
  onUpdate: (payload) => emit('update', payload),
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="fee-package-form-dialog"
      @open-auto-focus.prevent
    >
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Ubah Paket Biaya PPDB' : 'Tambah Paket Biaya PPDB' }}
        </DialogTitle>
        <DialogDescription>
          Gabungkan beberapa jenis biaya dalam satu paket beserta batas maksimal
          cicilan semester.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <div class="grid gap-4 sm:grid-cols-2">
            <FloatingField
              v-slot="{ componentField }"
              name="code"
              label="Kode Paket"
              required
            >
              <FormControl>
                <Input
                  v-bind="componentField"
                  name="code"
                  :disabled="submitting"
                />
              </FormControl>
            </FloatingField>

            <FloatingField
              v-slot="{ componentField }"
              name="name"
              label="Nama Paket"
              required
            >
              <FormControl>
                <Input
                  v-bind="componentField"
                  name="name"
                  :disabled="submitting"
                />
              </FormControl>
            </FloatingField>

            <FloatingField
              v-slot="{ value, handleChange }"
              name="maxInstallmentSemesters"
              label="Maksimal Cicilan"
              required
              always-float
            >
              <FormControl>
                <FormattedNumberInput
                  :model-value="value"
                  suffix=" semester"
                  numeric
                  :max-digits="2"
                  :disabled="submitting"
                  data-testid="fee-package-max-semesters-input"
                  @update:model-value="handleChange"
                />
              </FormControl>
            </FloatingField>

            <FloatingLabelField
              label="Status"
              :for="switchId"
              floating
            >
              <Select
                :model-value="values.isActive ? 'ACTIVE' : 'INACTIVE'"
                :disabled="submitting"
                @update:model-value="
                  (val) => setFieldValue('isActive', val === 'ACTIVE')
                "
              >
                <SelectTrigger
                  :id="switchId"
                  class="w-full"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="ACTIVE">Aktif</SelectItem>
                  <SelectItem value="INACTIVE">Nonaktif</SelectItem>
                </SelectContent>
              </Select>
            </FloatingLabelField>

            <FloatingField
              v-slot="{ componentField }"
              name="description"
              label="Deskripsi Paket"
              class="sm:col-span-2"
            >
              <FormControl>
                <Textarea
                  v-bind="componentField"
                  name="description"
                  rows="2"
                  :disabled="submitting"
                />
              </FormControl>
            </FloatingField>
          </div>

          <FeePackageItemsEditor
            :item-keys="itemKeys"
            :active-fee-type-options="activeFeeTypeOptions"
            :total-amount="totalAmount"
            :items-error="errors.items"
            :submitting="submitting"
            @add-item="addItem"
            @remove-item="removeItem"
            @select-fee-type="handleSelectFeeType"
          />
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="submitting"
          >
            {{ submitting ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
