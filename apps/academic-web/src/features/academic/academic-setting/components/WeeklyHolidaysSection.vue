<script setup lang="ts">
import { ref } from 'vue'
import { Loader2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { WEEKDAYS } from '../constants/weekdays'

defineProps<{
  draft: number[]
  isSaving: boolean
  canEdit?: boolean
}>()

const emit = defineEmits<{
  toggle: [weekday: number]
  save: []
  reset: []
}>()

const showDialog = ref(false)

const DISPLAY_WEEKDAYS = [
  WEEKDAYS[1],
  WEEKDAYS[2],
  WEEKDAYS[3],
  WEEKDAYS[4],
  WEEKDAYS[5],
  WEEKDAYS[6],
  WEEKDAYS[0],
] as const

function openDialog() {
  showDialog.value = true
}

function closeDialog() {
  emit('reset')
  showDialog.value = false
}

function handleSave() {
  emit('save')
  showDialog.value = false
}
</script>

<template>
  <div class="flex flex-wrap items-center gap-4">
    <div class="min-w-0 flex-1">
      <span class="text-sm text-muted-foreground">
        Hari Libur yang Berlaku&ensp;:&ensp;
      </span>
      <span class="text-sm font-semibold text-foreground">
        {{
          DISPLAY_WEEKDAYS.filter((d) => draft.includes(d.value))
            .map((d) => d.label)
            .join(', ') || '-'
        }}
      </span>
    </div>

    <Button
      v-if="canEdit"
      type="button"
      variant="outline"
      size="sm"
      class="shrink-0"
      @click="openDialog"
    >
      Edit
    </Button>
  </div>

  <Dialog
    :open="showDialog"
    @update:open="(open) => (open ? openDialog() : closeDialog())"
  >
    <DialogContent
      size="md"
      class="sm:max-w-xs"
    >
      <DialogHeader standard>
        <DialogTitle>Hari Libur Mingguan</DialogTitle>
        <DialogDescription>
          Atur hari libur mingguan yang berlaku untuk seluruh kelas.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-3">
        <p class="text-xs text-muted-foreground">
          Centang hari yang sekolah tidak aktif setiap minggunya.
        </p>
        <div class="space-y-3">
          <label
            v-for="day in DISPLAY_WEEKDAYS"
            :key="day.value"
            class="flex cursor-pointer items-center gap-3 py-1 select-none"
            :class="{ 'cursor-not-allowed opacity-60': isSaving }"
          >
            <Checkbox
              :id="`holiday-${day.value}`"
              :model-value="draft.includes(day.value)"
              :disabled="isSaving"
              @update:model-value="emit('toggle', day.value)"
            />
            <span class="text-sm font-medium text-foreground">
              {{ day.label }}
            </span>
          </label>
        </div>
      </DialogBody>

      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          size="sm"
          :disabled="isSaving"
          @click="closeDialog"
        >
          Batal
        </Button>
        <Button
          type="button"
          size="sm"
          :disabled="isSaving"
          @click="handleSave"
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
