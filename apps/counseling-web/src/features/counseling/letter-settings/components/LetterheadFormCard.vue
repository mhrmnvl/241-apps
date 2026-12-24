<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { formatRomanMonth } from '@/shared/format'
import {
  letterSettingsFormSchema,
  toUpdateLetterSettingsInput,
} from '../schemas/letterSettingsSchema'
import type {
  LetterAssetKind,
  LetterSettings,
  UpdateLetterSettingsInput,
} from '../types'
import LetterAssetUploadCard from './LetterAssetUploadCard.vue'
import LetterheadFormFields from './LetterheadFormFields.vue'

const props = defineProps<{
  settings: LetterSettings
  saving?: boolean
  uploadingAsset?: boolean
  uploadAsset: (payload: {
    kind: LetterAssetKind
    file: File
  }) => Promise<LetterSettings>
}>()

const emit = defineEmits<{
  save: [payload: UpdateLetterSettingsInput]
}>()

const { handleSubmit, resetForm, values } = useForm({
  validationSchema: letterSettingsFormSchema,
  initialValues: {
    institutionCode: '',
    academicYearCode: '',
    numberPattern: '',
    defaultCity: '',
    arabicInstitutionName: '',
    institutionTitle: '',
    accreditationBar: '',
    closingMottoArabic: '',
  },
})

watch(
  () => props.settings,
  (next) => {
    resetForm({
      values: {
        institutionCode: next.institutionCode,
        academicYearCode: next.academicYearCode,
        numberPattern: next.numberPattern,
        defaultCity: next.defaultCity,
        arabicInstitutionName: next.arabicInstitutionName,
        institutionTitle: next.institutionTitle,
        accreditationBar: next.accreditationBar ?? '',
        closingMottoArabic: next.closingMottoArabic,
      },
    })
  },
  { immediate: true },
)

const contact = computed(() =>
  [props.settings.addressLines, props.settings.phone, props.settings.email]
    .filter(Boolean)
    .join(' · '),
)

const previewNumber = computed(() => {
  const today = todayWib()
  const year = today.slice(0, 4)
  const roman = formatRomanMonth(today)
  return (values.numberPattern || '{seq}/{inst}/{code}/{romanMonth}/{year}')
    .replaceAll('{seq}', '001')
    .replaceAll('{inst}', values.institutionCode || 'MTs-241')
    .replaceAll('{code}', 'PO')
    .replaceAll('{ay}', values.academicYearCode || '26.27')
    .replaceAll('{romanMonth}', roman || 'XII')
    .replaceAll('{year}', year || '2026')
})

const onSubmit = handleSubmit((form) => {
  emit('save', toUpdateLetterSettingsInput(form))
})
</script>

<template>
  <div class="space-y-4">
    <Card
      gap="none"
      class="shadow-none"
    >
      <CardHeader standard>
        <CardTitle size="md">Kop Surat &amp; Format Penomoran</CardTitle>
      </CardHeader>
      <CardContent variant="standard">
        <form
          class="space-y-4"
          @submit.prevent="onSubmit"
        >
          <LetterheadFormFields
            :disabled="saving"
            :preview-number="previewNumber"
            :contact="contact"
          />

          <div class="flex justify-end">
            <Button
              type="submit"
              data-testid="save-letterhead-button"
              :disabled="saving"
            >
              {{ saving ? 'Menyimpan...' : 'Simpan Pengaturan Kop' }}
            </Button>
          </div>
        </form>
      </CardContent>
    </Card>

    <div class="grid gap-4 md:grid-cols-2">
      <LetterAssetUploadCard
        kind="LOGO"
        title="Logo Madrasah"
        hint="Format PNG, JPG, atau WebP transparan maksimal 5 MB"
        :attachment-id="settings.logoAttachmentId"
        :uploading="uploadingAsset"
        :upload-asset="uploadAsset"
      />
      <LetterAssetUploadCard
        kind="STAMP"
        title="Stempel Digital"
        hint="Gunakan PNG transparan untuk stempel resmi surat"
        :attachment-id="settings.stampAttachmentId"
        :uploading="uploadingAsset"
        :upload-asset="uploadAsset"
      />
    </div>
  </div>
</template>
