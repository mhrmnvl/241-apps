<script setup lang="ts">
import { useId } from 'vue'
import { AlertCircle } from '@lucide/vue'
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

const formId = useId()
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Ralat Kunci / Bonus Soal</DialogTitle>
        <DialogDescription>{{ descriptionText }}</DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <p
          v-if="loadingItems"
          class="text-control text-muted-foreground"
          role="status"
        >
          Memuat daftar soal…
        </p>
        <Alert
          v-else-if="loadFailed"
          variant="destructive"
        >
          <AlertCircle class="size-4" />
          <AlertDescription class="flex items-center justify-between gap-3">
            <span>Gagal memuat daftar soal.</span>
            <Button
              variant="outline"
              size="sm"
              @click="loadPackageItems()"
            >
              Coba lagi
            </Button>
          </AlertDescription>
        </Alert>
        <p
          v-else-if="!selectedItem"
          class="text-control text-muted-foreground"
        >
          Paket soal tidak memiliki soal.
        </p>
        <form
          v-else
          :id="formId"
          class="space-y-4"
          @submit.prevent="submit"
        >
          <Alert
            v-if="error"
            variant="destructive"
          >
            <AlertCircle class="size-4" />
            <AlertDescription>{{ error }}</AlertDescription>
          </Alert>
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
            Berlaku untuk seluruh kelas yang memakai paket soal ini. Sesi yang
            sudah selesai dihitung ulang dan nilainya dikirim ulang.
          </p>
        </form>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="saving"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          :form="formId"
          :disabled="loadingItems || !selectedItem || saving"
        >
          {{ saving ? 'Menyimpan…' : 'Simpan Ralat' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
