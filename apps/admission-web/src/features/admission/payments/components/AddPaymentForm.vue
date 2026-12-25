<script setup lang="ts">
import {
  formatRupiah,
  todayWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { FormControl, toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { computed, ref, watch } from 'vue'
import { MAX_DOCUMENT_BYTES } from '@/shared/format'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'
import { useAddPayment } from '../composables/useAddPayment'
import { addPaymentSchema } from '../schemas/addPaymentSchema'
import AddPaymentTransferFields from './AddPaymentTransferFields.vue'

const props = defineProps<{
  initialApplicationId?: string | null
  active: boolean
}>()

const emit = defineEmits<{ saved: []; cancel: [] }>()

const ACCEPTED = new Set(['image/jpeg', 'image/png', 'application/pdf'])

const search = ref('')
const enabled = computed(() => props.active)
const { eligibleQuery, isSaving, submitPayment } = useAddPayment(
  search,
  enabled,
)
const formOptions = useFormOptions()
const accounts = computed(() => formOptions.data.value?.bankAccounts ?? [])
const applicants = computed(() => eligibleQuery.data.value ?? [])
const today = todayWib()
const pickedFile = ref<File | null>(null)
const fileError = ref<string | null>(null)

const { values, handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(addPaymentSchema),
  initialValues: {
    applicationId: props.initialApplicationId ?? '',
    bankAccountId: '',
    bankName: '',
    senderAccountName: '',
    transferDate: today,
  },
})

watch(
  () => [props.active, props.initialApplicationId] as const,
  ([isActive, appId]) => {
    if (!isActive) return
    pickedFile.value = null
    fileError.value = null
    resetForm({
      values: {
        applicationId: appId ?? '',
        bankAccountId: '',
        bankName: '',
        senderAccountName: '',
        transferDate: today,
      },
    })
  },
  { immediate: true },
)

const selectedApplicant = computed(() =>
  applicants.value.find((a) => a.applicationId === values.applicationId),
)

function toStr(val: string | number | null | undefined): string {
  return val == null ? '' : String(val)
}

function pickFile(event: Event): void {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0] ?? null
  if (file && !ACCEPTED.has(file.type)) {
    fileError.value = 'Format berkas harus JPG, PNG, atau PDF.'
    pickedFile.value = null
    input.value = ''
    return
  }
  if (file && file.size > MAX_DOCUMENT_BYTES) {
    fileError.value = 'Ukuran berkas maksimal 10 MB.'
    pickedFile.value = null
    input.value = ''
    return
  }
  fileError.value = null
  pickedFile.value = file
}

const onSubmit = handleSubmit(async (parsed) => {
  if (!pickedFile.value) {
    fileError.value = 'Bukti transfer wajib diunggah.'
    return
  }
  await submitPayment(
    {
      applicationId: parsed.applicationId,
      bankAccountId: parsed.bankAccountId,
      bankName: parsed.bankName.trim(),
      senderAccountName: parsed.senderAccountName.trim(),
      transferDate: parsed.transferDate,
    },
    pickedFile.value,
  )
  emit('saved')
})
</script>

<template>
  <form
    class="space-y-3"
    @submit.prevent="onSubmit"
  >
    <SearchInput
      :model-value="search"
      label="Cari pendaftar yang belum bayar"
      @update:model-value="search = $event ?? ''"
    />

    <AdmissionField
      v-slot="{ value, handleChange }"
      name="applicationId"
      label="Pendaftar"
      required
    >
      <Select
        :model-value="toStr(value)"
        :disabled="isSaving"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="item in applicants"
            :key="item.applicationId"
            :value="item.applicationId"
          >
            {{ item.applicantName }} ({{ item.registrationNumber }}) —
            {{ formatRupiah(item.amount) }}
          </SelectItem>
        </SelectContent>
      </Select>
    </AdmissionField>

    <p
      v-if="selectedApplicant"
      class="rounded-md border bg-muted/20 p-3 text-control"
    >
      {{ selectedApplicant.applicantName }} · {{ selectedApplicant.waveName }} ·
      Tagihan {{ formatRupiah(selectedApplicant.amount) }}
    </p>

    <AddPaymentTransferFields
      :accounts="accounts"
      :today="today"
      :is-saving="isSaving"
      :file-name="pickedFile?.name"
      :file-error="fileError"
      @pick-file="pickFile"
      @clear-file="pickedFile = null"
    />

    <div class="flex justify-end gap-2 pt-2">
      <Button
        type="button"
        variant="outline"
        :disabled="isSaving"
        @click="emit('cancel')"
      >
        Batal
      </Button>
      <Button
        type="submit"
        :disabled="isSaving"
      >
        {{ isSaving ? 'Menyimpan…' : 'Simpan & Verifikasi' }}
      </Button>
    </div>
  </form>
</template>
