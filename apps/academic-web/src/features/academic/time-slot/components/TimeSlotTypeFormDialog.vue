<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { Loader2 } from '@lucide/vue'
import { toast } from 'vue-sonner'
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
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import { timeSlotApi } from '../api/timeSlotApi'
import { WEEK_DAYS } from '../constants'
import {
  initialTimeSlotTypeFormValues,
  timeSlotTypeFormSchema,
  toTimeSlotTypePayload,
} from '../schemas/timeSlotTypeSchema'
import type { Day, TimeSlotType } from '../types'

const props = defineProps<{
  open: boolean
  initialData?: TimeSlotType | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  success: []
}>()

const isSubmitting = ref(false)
const isLesson = ref(true)
const days = ref<Day[]>([])
const lessonHint = computed(() =>
  isLesson.value
    ? 'Slot biasa yang bisa diisi mata pelajaran.'
    : 'Kegiatan non-pelajaran (upacara, istirahat, dll).',
)
const daysHint = computed(() =>
  days.value.length === 0
    ? 'Tidak dipilih = berlaku setiap hari.'
    : 'Hanya berlaku pada hari yang dipilih.',
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: timeSlotTypeFormSchema,
  initialValues: initialTimeSlotTypeFormValues(),
})

function toggleDay(day: Day) {
  days.value = days.value.includes(day)
    ? days.value.filter((item) => item !== day)
    : [...days.value, day]
}

watch(
  () => [props.open, props.initialData] as const,
  ([isOpen, data]) => {
    if (!isOpen) return
    resetForm({ values: initialTimeSlotTypeFormValues(data) })
    isLesson.value = data ? data.isLesson : true
    days.value = data ? [...data.days] : []
  },
  { immediate: true },
)

const onSubmit = handleSubmit(async (values) => {
  isSubmitting.value = true
  try {
    const payload = toTimeSlotTypePayload(values, isLesson.value, days.value)
    if (props.initialData) {
      await timeSlotApi.updateType(props.initialData.id, payload)
      toast.success('Tipe jam berhasil diperbarui.')
    } else {
      await timeSlotApi.createType(payload)
      toast.success('Tipe jam berhasil ditambahkan.')
    }
    emit('success')
    emit('update:open', false)
  } catch (error: unknown) {
    toast.error(readServiceError(error, 'Gagal menyimpan tipe jam.'))
  } finally {
    isSubmitting.value = false
  }
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle
          >{{ initialData ? 'Ubah' : 'Tambah' }} Tipe Jam</DialogTitle
        >
        <DialogDescription>
          Atur kode, nama, durasi baku, jenis, dan hari berlaku tipe jam.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <FloatingField
            v-slot="{ componentField }"
            name="code"
            label="Kode"
            required
          >
            <FormControl>
              <Input
                :disabled="isSubmitting || Boolean(initialData)"
                v-bind="componentField"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="name"
            label="Nama"
            required
          >
            <FormControl>
              <Input
                :disabled="isSubmitting"
                v-bind="componentField"
              />
            </FormControl>
          </FloatingField>

          <FloatingField
            v-slot="{ componentField }"
            name="defaultDurationMinutes"
            label="Durasi (menit)"
            required
          >
            <div class="space-y-1">
              <FormControl>
                <Input
                  type="number"
                  min="1"
                  max="600"
                  :disabled="isSubmitting"
                  v-bind="componentField"
                />
              </FormControl>
              <p class="text-xs text-muted-foreground">
                Mengisi otomatis jam selesai saat baris baru ditambahkan. Jam
                yang sudah tersimpan tidak ikut berubah.
              </p>
            </div>
          </FloatingField>

          <div class="space-y-2">
            <Label for="time-slot-type-is-lesson">Jenis</Label>
            <div class="flex items-center gap-3 rounded-md border p-3">
              <Switch
                id="time-slot-type-is-lesson"
                :model-value="isLesson"
                :disabled="isSubmitting"
                @update:model-value="(val: boolean) => (isLesson = val)"
              />
              <div class="space-y-0.5">
                <p class="text-sm font-medium">
                  {{ isLesson ? 'Pelajaran' : 'Khusus' }}
                </p>
                <p class="text-xs text-muted-foreground">{{ lessonHint }}</p>
              </div>
            </div>
          </div>

          <div class="space-y-2">
            <Label>Hari Berlaku</Label>
            <div class="flex flex-wrap gap-2">
              <Button
                v-for="day in WEEK_DAYS"
                :key="day.value"
                type="button"
                size="sm"
                :variant="days.includes(day.value) ? 'default' : 'outline'"
                :disabled="isSubmitting"
                @click="toggleDay(day.value)"
              >
                {{ day.short }}
              </Button>
            </div>
            <p class="text-xs text-muted-foreground">{{ daysHint }}</p>
          </div>
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="isSubmitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="isSubmitting"
          >
            <Loader2
              v-if="isSubmitting"
              class="size-4 animate-spin"
            />
            {{ initialData ? 'Simpan' : 'Tambah' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
