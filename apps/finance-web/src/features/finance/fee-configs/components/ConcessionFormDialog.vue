<script setup lang="ts">
import { AppCombobox, FormDialog } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { PAYER_KINDS } from '../../shared/config'
import type {
  ApplicantRefItem,
  CreateConcessionPayload,
  FeeTypeItem,
  StudentFeeConcessionItem,
  StudentRefItem,
  UpdateConcessionPayload,
} from '../../shared/types'
import { useConcessionForm } from '../composables/useConcessionForm'
import type { PayerLookupDisplay } from '../composables/useFeeConfigs'
import ConcessionDiscountFields from './ConcessionDiscountFields.vue'

const props = defineProps<{
  open: boolean
  feeTypes: FeeTypeItem[]
  students: StudentRefItem[]
  applicants: ApplicantRefItem[]
  payersByUserId: ReadonlyMap<string, PayerLookupDisplay>
  editing: StudentFeeConcessionItem | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateConcessionPayload]
  update: [payload: { id: string; data: UpdateConcessionPayload }]
}>()

const {
  values,
  setFieldValue,
  feeTypeOptions,
  userOptions,
  selectPayerKind,
  onSubmit,
} = useConcessionForm(props, {
  onCreate: (payload) => emit('create', payload),
  onUpdate: (payload) => emit('update', payload),
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Keringanan Biaya' : 'Tambah Keringanan Biaya'"
    description="Tetapkan potongan otomatis per santri atau pendaftar untuk jenis biaya tertentu pada rentang tanggal berlaku."
    size="xl"
    two-columns
    data-testid="concession-form-dialog"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    @update:open="emit('update:open', $event)"
    @open-auto-focus.prevent
    @submit="onSubmit"
  >
    <Alert
      v-if="errorMessage"
      variant="destructive"
      role="alert"
      class="sm:col-span-2"
    >
      <AlertDescription>{{ errorMessage }}</AlertDescription>
    </Alert>

    <div
      v-if="!editing"
      role="group"
      aria-label="Jenis Penerima Keringanan"
      class="flex flex-wrap gap-2 sm:col-span-2"
    >
      <Button
        type="button"
        :variant="
          values.payerKind === PAYER_KINDS.STUDENT ? 'default' : 'outline'
        "
        :disabled="submitting"
        data-testid="concession-payer-student"
        @click="selectPayerKind(PAYER_KINDS.STUDENT)"
      >
        Santri Aktif
      </Button>
      <Button
        type="button"
        :variant="
          values.payerKind === PAYER_KINDS.APPLICANT ? 'default' : 'outline'
        "
        :disabled="submitting"
        data-testid="concession-payer-applicant"
        @click="selectPayerKind(PAYER_KINDS.APPLICANT)"
      >
        Pendaftar PSB
      </Button>
    </div>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="userId"
      :label="
        values.payerKind === 'APPLICANT' ? 'Pendaftar PSB' : 'Santri Aktif'
      "
      required
      always-float
    >
      <FormControl>
        <AppCombobox
          :model-value="typeof value === 'string' ? value : ''"
          :options="userOptions"
          :disabled="Boolean(editing) || submitting"
          placeholder="Cari nama atau kode"
          data-testid="concession-user-select"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="feeTypeId"
      label="Jenis Biaya"
      required
      always-float
    >
      <FormControl>
        <AppCombobox
          :model-value="typeof value === 'string' ? value : ''"
          :options="feeTypeOptions"
          :disabled="Boolean(editing) || submitting"
          placeholder="Pilih jenis biaya"
          data-testid="concession-fee-type-select"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <ConcessionDiscountFields
      :discount-type="values.discountType"
      :effective-to="values.effectiveTo ?? ''"
      :is-active="values.isActive"
      :submitting="submitting"
      @clear-effective-to="setFieldValue('effectiveTo', '')"
      @update:is-active="setFieldValue('isActive', $event)"
    />
  </FormDialog>
</template>
