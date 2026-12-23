<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import type {
  AccountItem,
  CreateFeeTypePayload,
  FeeTypeItem,
  FundItem,
  UpdateFeeTypePayload,
} from '../../shared/types'
import { useFeeTypeForm } from '../composables/useFeeTypeForm'
import FeeTypeAccountFields from './FeeTypeAccountFields.vue'

const props = defineProps<{
  open: boolean
  funds: FundItem[]
  accounts: AccountItem[]
  editing: FeeTypeItem | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateFeeTypePayload]
  update: [payload: { id: string; data: UpdateFeeTypePayload }]
}>()

const {
  values,
  setFieldValue,
  operationalFundOptions,
  receivableCoaOptions,
  revenueCoaOptions,
  inflowCategoryOptions,
  handleFundChange,
  handleCategoryChange,
  onSubmit,
} = useFeeTypeForm(props, {
  onCreate: (payload) => emit('create', payload),
  onUpdate: (payload) => emit('update', payload),
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Jenis Biaya' : 'Tambah Jenis Biaya'"
    description="Tetapkan pos dana operasional, kategori pemasukan, serta akun piutang dan pendapatan untuk jenis biaya ini."
    size="xl"
    two-columns
    data-testid="fee-type-form-dialog"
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

    <FloatingField
      v-slot="{ componentField }"
      name="code"
      label="Kode Jenis Biaya"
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
      label="Nama Jenis Biaya"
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

    <FeeTypeAccountFields
      :operational-fund-options="operationalFundOptions"
      :inflow-category-options="inflowCategoryOptions"
      :receivable-coa-options="receivableCoaOptions"
      :revenue-coa-options="revenueCoaOptions"
      :fund-selected="Boolean(values.fundId)"
      :is-active="values.isActive"
      :submitting="submitting"
      @fund-change="handleFundChange"
      @category-change="handleCategoryChange"
      @update:is-active="setFieldValue('isActive', $event)"
    />
  </FormDialog>
</template>
