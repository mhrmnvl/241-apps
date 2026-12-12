<script setup lang="ts">
import { FileDropzone, FormattedNumberInput } from '@mts241alikhlash/ui'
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
import { computed } from 'vue'
import { vDigits } from '@/shared/vDigits'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import OptionSelect from '../../shared/components/OptionSelect.vue'
import { useFormOptions } from '../../shared/composables/useFormOptions'
import { isKipScholarship } from '../schemas/commonSchemas'

const props = defineProps<{
  open: boolean
  index: number
  categoryId: string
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
const showKip = computed(() =>
  isKipScholarship(
    formOptions.data.value?.scholarshipCategories ?? [],
    props.categoryId,
  ),
)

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
        <DialogTitle>Beasiswa</DialogTitle>
        <DialogDescription>
          Isi rincian beasiswa atau kartu bantuan pendidikan.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <div class="grid gap-x-4 gap-y-1 sm:grid-cols-2">
          <AdmissionField
            v-slot="{ componentField }"
            :name="`scholarships[${index}].year`"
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
            v-slot="{ value, handleChange, errorMessage }"
            :name="`scholarships[${index}].categoryId`"
            label="Kategori"
            required
          >
            <OptionSelect
              label="Kategori"
              :model-value="toStr(value)"
              :options="formOptions.data.value?.scholarshipCategories ?? []"
              :invalid="!!errorMessage"
              :disabled="!editable"
              @update:model-value="handleChange"
            />
          </AdmissionField>

          <AdmissionField
            v-if="showKip"
            v-slot="{ componentField }"
            :name="`scholarships[${index}].kipNumber`"
            label="No. KIP/PIP"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                maxlength="30"
                :disabled="!editable"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ componentField }"
            :name="`scholarships[${index}].scholarshipName`"
            label="Nama Beasiswa"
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
            :name="`scholarships[${index}].providerName`"
            label="Instansi Pemberi"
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
            :name="`scholarships[${index}].providerTypeId`"
            label="Jenis Instansi"
            required
          >
            <OptionSelect
              label="Jenis Instansi"
              :model-value="toStr(value)"
              :options="formOptions.data.value?.scholarshipProviderTypes ?? []"
              :invalid="!!errorMessage"
              :disabled="!editable"
              @update:model-value="handleChange"
            />
          </AdmissionField>

          <AdmissionField
            v-slot="{ componentField }"
            :name="`scholarships[${index}].duration`"
            label="Jangka Waktu"
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="!editable"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ value, setValue }"
            :name="`scholarships[${index}].amount`"
            label="Jumlah"
          >
            <FormControl>
              <FormattedNumberInput
                :name="`scholarships[${index}].amount`"
                :model-value="toStr(value)"
                prefix="Rp. "
                suffix=",-"
                thousands
                :max-digits="12"
                :disabled="!editable"
                @update:model-value="setValue"
              />
            </FormControl>
          </AdmissionField>
        </div>

        <div class="space-y-2 text-control">
          <p class="font-medium">Lampiran</p>
          <FileDropzone
            v-if="editable"
            :file-name="fileName"
            clearable
            :disabled="uploading"
            aria-label="Pilih lampiran beasiswa"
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
