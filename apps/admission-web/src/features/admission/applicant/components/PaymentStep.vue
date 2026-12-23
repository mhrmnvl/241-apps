<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { DatePicker, FileDropzone } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  FormControl,
  FormField,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { computed, ref, watch } from 'vue'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'
import type { PreviewableFile } from '../../shared/types'
import { paymentSchema } from '../schemas/achievementsAndPaymentSchemas'
import type { AdmissionPaymentDto, PaymentForm } from '../types'
import BankAccountCards from './BankAccountCards.vue'
import PaymentStatusCard from './PaymentStatusCard.vue'

const props = defineProps<{
  applicationPayment: AdmissionPaymentDto | null
  editable: boolean
  waveFull: boolean
  paymentFile: File | null
  uploadingPayment: boolean
  onFileChange: (event: Event) => void
  onUpload: () => Promise<void>
  onPreview?: (file: PreviewableFile) => void
}>()

const model = defineModel<PaymentForm>({ required: true })
const formOptions = useFormOptions()
const accounts = computed(() => formOptions.data.value?.bankAccounts ?? [])
const today = todayWib()
const fileError = ref<string | null>(null)

const { values, validate, setValues, setFieldValue } = useForm({
  validationSchema: toTypedSchema(paymentSchema),
  initialValues: model.value,
})

watch(model, (next) => setValues(next, false))
watch(values, (next) => Object.assign(model.value, next), { deep: true })

const canUpload = computed(
  () =>
    props.editable &&
    props.applicationPayment?.status !== 'VERIFIED' &&
    !props.waveFull,
)

function toStr(val: string | number | null | undefined): string {
  return val == null ? '' : String(val)
}

function pickFile(event: Event): void {
  fileError.value = null
  props.onFileChange(event)
}

async function submitUpload(): Promise<void> {
  const result = await validate()
  fileError.value = props.paymentFile ? null : 'Bukti transfer wajib diunggah.'
  if (!result.valid || !props.paymentFile) return
  await props.onUpload()
}
</script>

<template>
  <div class="space-y-4">
    <Alert
      v-if="waveFull && applicationPayment?.status !== 'VERIFIED'"
      variant="destructive"
    >
      <AlertTitle>Kuota gelombang penuh</AlertTitle>
      <AlertDescription>
        Pembayaran tidak dapat diunggah karena kuota gelombang telah terpenuhi.
      </AlertDescription>
    </Alert>

    <PaymentStatusCard
      v-if="applicationPayment"
      :payment="applicationPayment"
      :on-preview="onPreview"
    />

    <section
      v-if="canUpload"
      class="space-y-4"
    >
      <FormField
        v-slot="{ errorMessage }"
        name="bankAccountId"
      >
        <BankAccountCards
          :accounts="accounts"
          :selected-id="values.bankAccountId ?? ''"
          :error-message="errorMessage"
          @select="setFieldValue('bankAccountId', $event)"
        />
      </FormField>

      <div class="grid gap-x-4 gap-y-1 sm:grid-cols-2">
        <AdmissionField
          v-slot="{ componentField }"
          name="bankName"
          label="Bank Pengirim"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              maxlength="100"
            />
          </FormControl>
        </AdmissionField>

        <AdmissionField
          v-slot="{ componentField }"
          name="senderAccountName"
          label="Nama Pemilik Rekening Pengirim"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              maxlength="100"
            />
          </FormControl>
        </AdmissionField>

        <AdmissionField
          v-slot="{ value, setValue }"
          name="transferDate"
          label="Tanggal Transfer"
          required
          always-float
        >
          <FormControl>
            <div class="birth-date-picker">
              <DatePicker
                :model-value="toStr(value)"
                :max-date="today"
                placeholder=""
                @update:model-value="setValue"
              />
            </div>
          </FormControl>
        </AdmissionField>

        <div class="space-y-2 sm:col-span-2">
          <p class="text-control font-medium">
            Bukti Transfer <span class="text-destructive">*</span>
          </p>
          <FileDropzone
            :file-name="paymentFile?.name"
            :disabled="uploadingPayment"
            :invalid="!!fileError"
            aria-label="Pilih bukti transfer"
            hint="JPG, PNG, atau PDF, maks. 10 MB"
            @change="pickFile"
          />
          <p
            v-if="fileError"
            class="text-control text-destructive"
          >
            {{ fileError }}
          </p>
        </div>
      </div>

      <div class="flex flex-wrap items-center justify-between gap-3">
        <p
          v-if="uploadingPayment"
          role="status"
          class="text-control"
        >
          Mengunggah bukti pembayaran…
        </p>
        <Button
          type="button"
          :disabled="uploadingPayment || accounts.length === 0"
          @click="submitUpload"
        >
          {{
            uploadingPayment
              ? 'Mengunggah…'
              : applicationPayment?.proofFile
                ? 'Unggah Ulang'
                : 'Unggah'
          }}
        </Button>
      </div>
    </section>
  </div>
</template>
