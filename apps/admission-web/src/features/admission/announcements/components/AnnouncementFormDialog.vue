<script setup lang="ts">
import { Loader2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { FormControl, toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { computed, watch } from 'vue'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import type { WaveSummaryDto } from '../../shared/types'
import { ALL_WAVES, announcementSchema } from '../schemas/announcementSchema'
import type { AnnouncementDto, AnnouncementFormPayload } from '../types'

const props = defineProps<{
  open: boolean
  announcement: AnnouncementDto | null
  waves: WaveSummaryDto[]
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [payload: AnnouncementFormPayload]
}>()

const isEdit = computed(() => Boolean(props.announcement))

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(announcementSchema),
  initialValues: { title: '', content: '', waveId: ALL_WAVES },
})

watch(
  () => [props.open, props.announcement] as const,
  ([isOpen, current]) => {
    if (!isOpen) return
    resetForm({
      values: {
        title: current?.title ?? '',
        content: current?.content ?? '',
        waveId: current?.waveId ?? ALL_WAVES,
      },
    })
  },
  { immediate: true },
)

function toStr(val: string | number | null | undefined): string {
  return val == null ? ALL_WAVES : String(val)
}

const onSubmit = handleSubmit((parsed) => {
  emit('save', {
    title: parsed.title.trim(),
    content: parsed.content.trim(),
    waveId: parsed.waveId === ALL_WAVES ? null : parsed.waveId,
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{ isEdit ? 'Ubah Pengumuman' : 'Buat Pengumuman' }}
        </DialogTitle>
        <DialogDescription>
          Pengumuman dapat ditujukan ke seluruh gelombang atau gelombang
          tertentu.
        </DialogDescription>
      </DialogHeader>
      <div class="min-h-0 flex-1 overflow-y-auto">
        <form
          id="announcement-form"
          class="dialog-body space-y-2"
          @submit.prevent="onSubmit"
        >
          <AdmissionField
            v-slot="{ componentField }"
            name="title"
            label="Judul"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                :disabled="isSaving"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ componentField }"
            name="content"
            label="Isi Pengumuman"
            required
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                class="min-h-24 resize-none"
                :disabled="isSaving"
              />
            </FormControl>
          </AdmissionField>

          <AdmissionField
            v-slot="{ value, handleChange }"
            name="waveId"
            label="Gelombang"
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
                <SelectItem :value="ALL_WAVES">Semua Gelombang</SelectItem>
                <SelectItem
                  v-for="wave in waves"
                  :key="wave.id"
                  :value="wave.id"
                >
                  {{ wave.name }}
                </SelectItem>
              </SelectContent>
            </Select>
          </AdmissionField>
        </form>
      </div>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="isSaving"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="announcement-form"
          :disabled="isSaving"
        >
          <Loader2
            v-if="isSaving"
            class="size-4 animate-spin"
          />
          {{ isSaving ? 'Menyimpan...' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
