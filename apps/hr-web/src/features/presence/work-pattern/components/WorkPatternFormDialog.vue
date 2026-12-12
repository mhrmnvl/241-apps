<script setup lang="ts">
import { ref, watch } from 'vue'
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
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { Switch } from '@mts241alikhlash/ui/switch'
import { defaultWeek } from '../schemas/workPatternSchemas'
import { WEEKDAY_LABEL, type WorkPattern, type WorkPatternDay } from '../types'

const props = defineProps<{
  open: boolean
  editing: WorkPattern | null
  isSaving: boolean
  canDelete: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [
    payload: {
      id?: string
      name: string
      graceMinutes: number
      isDefault: boolean
      days: WorkPatternDay[]
    },
  ]
  requestDelete: [pattern: WorkPattern]
}>()

const name = ref('')
const graceMinutes = ref(15)
const isDefault = ref(false)
const days = ref<WorkPatternDay[]>(defaultWeek())

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    if (editing) {
      name.value = editing.name
      graceMinutes.value = editing.graceMinutes
      isDefault.value = editing.isDefault
      days.value = editing.days.map((d) => ({
        weekday: d.weekday,
        isWorkingDay: d.isWorkingDay,
        startTime: d.startTime || '07:00',
        endTime: d.endTime || '14:00',
      }))
    } else {
      name.value = ''
      graceMinutes.value = 15
      isDefault.value = false
      days.value = defaultWeek()
    }
  },
  { immediate: true },
)

function handleSave() {
  const trimmed = name.value.trim()
  if (!trimmed) return
  emit('save', {
    ...(props.editing ? { id: props.editing.id } : {}),
    name: trimmed,
    graceMinutes: Math.max(0, Math.min(120, Number(graceMinutes.value) || 0)),
    isDefault: isDefault.value,
    days: days.value,
  })
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Ubah Pola Kerja' : 'Tambah Pola Kerja Baru' }}
        </DialogTitle>
        <DialogDescription>
          Atur jam kerja harian dan batas toleransi keterlambatan.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div class="grid grid-cols-1 gap-4 sm:grid-cols-3">
          <div class="space-y-1.5 sm:col-span-2">
            <Label for="wp-name">Nama Pola Kerja</Label>
            <Input
              id="wp-name"
              v-model="name"
              placeholder="Mis. Reguler Guru"
              :disabled="isSaving"
            />
          </div>
          <div class="space-y-1.5">
            <Label for="wp-grace">Toleransi (menit)</Label>
            <Input
              id="wp-grace"
              v-model.number="graceMinutes"
              type="number"
              min="0"
              max="120"
              :disabled="isSaving"
            />
          </div>
        </div>

        <div class="flex items-center justify-between rounded-lg border p-3">
          <Label
            for="wp-default"
            class="cursor-pointer font-medium"
          >
            Jadikan Pola Kerja Default
          </Label>
          <Switch
            id="wp-default"
            :model-value="isDefault"
            :disabled="isSaving"
            @update:model-value="isDefault = $event"
          />
        </div>

        <div class="space-y-2">
          <p class="text-sm font-medium">Jadwal Harian</p>
          <div class="divide-y rounded-lg border">
            <div
              v-for="day in days"
              :key="day.weekday"
              class="flex flex-wrap items-center justify-between gap-3 px-3 py-2"
            >
              <div class="flex items-center gap-3">
                <Switch
                  :model-value="day.isWorkingDay"
                  :disabled="isSaving"
                  @update:model-value="day.isWorkingDay = $event"
                />
                <span class="w-16 text-sm font-medium">
                  {{ WEEKDAY_LABEL[day.weekday] }}
                </span>
              </div>
              <div
                v-if="day.isWorkingDay"
                class="flex items-center gap-2"
              >
                <Input
                  v-model="day.startTime"
                  type="time"
                  class="w-32"
                  :disabled="isSaving"
                />
                <span class="text-muted-foreground">–</span>
                <Input
                  v-model="day.endTime"
                  type="time"
                  class="w-32"
                  :disabled="isSaving"
                />
              </div>
              <span
                v-else
                class="text-xs text-muted-foreground"
              >
                Libur
              </span>
            </div>
          </div>
        </div>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <div>
          <Button
            v-if="editing && !editing.isDefault && canDelete"
            type="button"
            variant="destructive"
            :disabled="isSaving"
            @click="emit('requestDelete', editing)"
          >
            Hapus Pola
          </Button>
        </div>
        <div class="flex gap-2">
          <Button
            type="button"
            variant="outline"
            :disabled="isSaving"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="button"
            :disabled="isSaving || !name.trim()"
            @click="handleSave"
          >
            Simpan
          </Button>
        </div>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
