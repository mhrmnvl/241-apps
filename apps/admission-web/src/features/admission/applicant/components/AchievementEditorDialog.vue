<script setup lang="ts">
import { FileDropzone } from '@mts241alikhlash/ui'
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
import { FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { vDigits } from '@/shared/vDigits'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import OptionSelect from '../../shared/components/OptionSelect.vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'

defineProps<{
  open: boolean
  index: number
  fileName: string
  editable: boolean
  uploading: boolean
}>()

const emit = defineEmits<{
  close: []
  save: []
  attach: [event: Event]
  clearAttachment: []
}>()

const formOptions = useFormOptions()

function toStr(val: string | number | null | undefined): string {
  return val == null ? '' : String(val)
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="!$event && emit('close')"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Prestasi</DialogTitle>
        <DialogDescription>
          Isi rincian prestasi dan unggah sertifikat bila ada.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <div class="grid gap-x-4 gap-y-1 sm:grid-cols-2">
          <AdmissionField
            v-slot="{ componentField }"
            :name="`achievements[${index}].year`"
            label="Tahun"
            required
          >
            <FormControl>
              <Input
                v-digits
                v-bind="componentField"
                inputmode="numeric"
                maxlength="4"
                :disabled="!editable"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ componentField }"
            :name="`achievements[${index}].competitionName`"
            label="Nama Lomba"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="!editable"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ value, handleChange, errorMessage }"
            :name="`achievements[${index}].competitionFieldId`"
            label="Bidang"
            required
          >
            <OptionSelect
              label="Bidang"
              :model-value="toStr(value)"
              :options="formOptions.data.value?.competitionFields ?? []"
              :invalid="!!errorMessage"
              :disabled="!editable"
              @update:model-value="handleChange"
            />
          </AdmissionField>

          <AdmissionField
            v-slot="{ value, handleChange, errorMessage }"
            :name="`achievements[${index}].competitionLevelId`"
            label="Tingkat"
            required
          >
            <OptionSelect
              label="Tingkat"
              :model-value="toStr(value)"
              :options="formOptions.data.value?.competitionLevels ?? []"
              :invalid="!!errorMessage"
              :disabled="!editable"
              @update:model-value="handleChange"
            />
          </AdmissionField>

          <AdmissionField
            v-slot="{ componentField }"
            :name="`achievements[${index}].rank`"
            label="Peringkat"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="!editable"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ componentField }"
            :name="`achievements[${index}].organizer`"
            label="Penyelenggara"
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="!editable"
              />
            </FormControl>
          </AdmissionField>
        </div>

        <div class="space-y-2 text-control">
          <p class="font-medium">Lampiran Sertifikat</p>
          <FileDropzone
            v-if="editable"
            :file-name="fileName"
            clearable
            :disabled="uploading"
            aria-label="Pilih lampiran prestasi"
            hint="JPG, PNG, atau PDF, maks. 5 MB"
            @change="emit('attach', $event)"
            @clear="emit('clearAttachment')"
          />
          <p
            v-else
            class="text-muted-foreground"
          >
            {{ fileName || 'Tidak ada lampiran.' }}
          </p>
        </div>
      </DialogBody>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          variant="outline"
          :disabled="uploading"
          @click="emit('close')"
        >
          Batal
        </Button>
        <Button
          v-if="editable"
          :disabled="uploading"
          @click="emit('save')"
        >
          {{ uploading ? 'Mengunggah…' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
