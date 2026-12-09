<script setup lang="ts">
import { watch } from 'vue'
import { RefreshCw, Save } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import { useForm } from '@mts241alikhlash/ui/form'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { letterheadFormSchema } from '../schemas/settingsSchemas'
import type {
  CorrespondenceSetting,
  SettingAssetSlot,
  SettingAssetUrls,
  UpdateSettingPayload,
} from '../types'
import LetterheadAssetsCard from './LetterheadAssetsCard.vue'
import LetterheadIdentityCard from './LetterheadIdentityCard.vue'
import LetterheadNumberingCard from './LetterheadNumberingCard.vue'

const props = defineProps<{
  setting: CorrespondenceSetting | undefined
  isLoading: boolean
  isError: boolean
  canManage: boolean
  saving: boolean
  uploadingSlot: SettingAssetSlot | null
  assetUrls: SettingAssetUrls
}>()

const emit = defineEmits<{
  save: [payload: UpdateSettingPayload]
  uploadAsset: [payload: { slot: SettingAssetSlot; file: File }]
  retry: []
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: letterheadFormSchema,
  initialValues: {
    institutionTitle: '',
    arabicInstitutionName: '',
    addressLines: '',
    phone: '',
    email: '',
    accreditationBar: '',
    institutionCode: '',
    defaultCity: '',
    defaultNumberPattern: '',
    closingMottoArabic: '',
  },
})

watch(
  () => props.setting,
  (setting) => {
    if (!setting) return
    resetForm({
      values: {
        institutionTitle: setting.institutionTitle,
        arabicInstitutionName: setting.arabicInstitutionName,
        addressLines: setting.addressLines,
        phone: setting.phone ?? '',
        email: setting.email ?? '',
        accreditationBar: setting.accreditationBar ?? '',
        institutionCode: setting.institutionCode,
        defaultCity: setting.defaultCity,
        defaultNumberPattern: setting.defaultNumberPattern,
        closingMottoArabic: setting.closingMottoArabic,
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (!props.canManage) return
  emit('save', {
    institutionTitle: form.institutionTitle.trim(),
    arabicInstitutionName: form.arabicInstitutionName.trim(),
    addressLines: form.addressLines.trim(),
    phone: form.phone.trim() || null,
    email: form.email.trim() || null,
    accreditationBar: form.accreditationBar.trim() || null,
    institutionCode: form.institutionCode.trim(),
    defaultCity: form.defaultCity.trim(),
    defaultNumberPattern: form.defaultNumberPattern.trim(),
    closingMottoArabic: form.closingMottoArabic.trim(),
  })
})
</script>

<template>
  <div class="space-y-4">
    <div
      v-if="isLoading"
      class="space-y-4"
    >
      <Card
        gap="none"
        class="shadow-none"
      >
        <CardContent
          variant="standard"
          class="space-y-3"
        >
          <Skeleton class="h-6 w-48" />
          <Skeleton class="h-10 w-full" />
          <Skeleton class="h-10 w-full" />
        </CardContent>
      </Card>
    </div>

    <Alert
      v-else-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat pengaturan kop surat</AlertTitle>
      <AlertDescription
        class="flex flex-wrap items-center justify-between gap-2"
      >
        <span>Terjadi gangguan saat mengambil pengaturan persuratan.</span>
        <Button
          type="button"
          variant="outline"
          @click="emit('retry')"
        >
          <RefreshCw aria-hidden="true" />
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <template v-else-if="setting">
      <form
        class="space-y-4"
        @submit.prevent="onSubmit"
      >
        <div class="grid gap-4 lg:grid-cols-2">
          <LetterheadIdentityCard :disabled="!canManage || saving" />
          <LetterheadNumberingCard :disabled="!canManage || saving" />
        </div>

        <div
          v-if="canManage"
          class="flex justify-end"
        >
          <Button
            type="submit"
            :disabled="saving"
            data-testid="save-settings-button"
          >
            <Save aria-hidden="true" />
            {{ saving ? 'Menyimpan...' : 'Simpan Pengaturan' }}
          </Button>
        </div>
      </form>

      <LetterheadAssetsCard
        :can-manage="canManage"
        :uploading-slot="uploadingSlot"
        :asset-urls="assetUrls"
        @upload-asset="emit('uploadAsset', $event)"
      />
    </template>
  </div>
</template>
