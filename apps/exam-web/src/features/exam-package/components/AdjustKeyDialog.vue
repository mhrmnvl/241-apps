<script setup lang="ts">
import { FormDialog, ServiceUnavailable } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { ExamPackageItemView } from '../types'
import { RESOLUTIONS, resolutionLabel } from '../types'
import { useAdjustKeyDialog } from '../composables/useAdjustKeyDialog'
import AdjustKeyOverrideFields from './AdjustKeyOverrideFields.vue'

const props = defineProps<{
  open: boolean
  packageId: string
  title?: string
  item?: ExamPackageItemView
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  adjusted: [rescoredSessions: number]
}>()

const {
  items,
  selectedItem,
  values,
  loadingItems,
  loadFailed,
  descriptionText,
  saving,
  error,
  loadPackageItems,
  submit,
} = useAdjustKeyDialog(props, (rescored) => {
  emit('adjusted', rescored)
  emit('update:open', false)
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Ralat Kunci / Bonus Soal"
    :description="descriptionText"
    submit-label="Simpan Ralat"
    submitting-label="Menyimpan..."
    :submitting="saving"
    :submit-disabled="loadingItems || !selectedItem"
    :error-message="error"
    @update:open="emit('update:open', $event)"
    @submit="submit"
  >
    <p
      v-if="loadingItems"
      class="text-control text-muted-foreground"
      role="status"
    >
      Memuat daftar soal…
    </p>
    <ServiceUnavailable
      v-else-if="loadFailed"
      subject="Daftar soal"
      message="Terjadi gangguan saat mengambil data."
      :retry="() => void loadPackageItems()"
    />
    <p
      v-else-if="!selectedItem"
      class="text-control text-muted-foreground"
    >
      Paket soal tidak memiliki soal.
    </p>
    <template v-else>
      <FloatingField
        v-if="!item"
        v-slot="{ value, handleChange }"
        name="questionId"
        label="Soal"
        required
      >
        <Select
          :model-value="typeof value === 'string' ? value : ''"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="entry in items"
              :key="entry.questionId"
              :value="entry.questionId"
            >
              Soal {{ entry.position }} ·
              {{ entry.summary || 'Tanpa ringkasan' }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingField>
      <FloatingField
        v-slot="{ value, handleChange }"
        name="resolution"
        label="Perlakuan"
        required
      >
        <Select
          :model-value="typeof value === 'string' ? value : 'BONUS_ALL'"
          @update:model-value="handleChange"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem
              v-for="option in RESOLUTIONS"
              :key="option"
              :value="option"
            >
              {{ resolutionLabel(option) }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingField>
      <AdjustKeyOverrideFields
        v-if="values.resolution === 'KEY_OVERRIDE'"
        :type="selectedItem.type"
      />
      <FloatingField
        v-slot="{ componentField }"
        name="reason"
        label="Alasan"
        required
      >
        <FormControl>
          <Textarea
            v-bind="componentField"
            maxlength="300"
            rows="3"
          />
        </FormControl>
      </FloatingField>
      <p class="text-control text-muted-foreground">
        Berlaku untuk seluruh kelas yang memakai paket soal ini. Sesi yang sudah
        selesai dihitung ulang dan nilainya dikirim ulang.
      </p>
    </template>
  </FormDialog>
</template>
