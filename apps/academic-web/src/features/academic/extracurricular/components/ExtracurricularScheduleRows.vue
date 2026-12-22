<script setup lang="ts">
import { WEEKDAY_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { Plus, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { ScheduleDraft } from '../types'

defineProps<{
  idPrefix: string
  schedules: ScheduleDraft[]
  errors: Record<number, string>
  disabled: boolean
}>()

const emit = defineEmits<{
  add: []
  remove: [index: number]
  update: [index: number, patch: Partial<ScheduleDraft>]
}>()
</script>

<template>
  <section class="space-y-2">
    <h3 class="text-sm font-medium">Jadwal Latihan</h3>
    <p
      v-if="schedules.length === 0"
      class="text-sm text-muted-foreground"
    >
      Belum ada jadwal latihan.
    </p>

    <div
      v-for="(schedule, index) in schedules"
      :key="index"
      class="space-y-1"
    >
      <div
        class="grid grid-cols-[8rem_6.5rem_6.5rem_1fr_auto] items-start gap-2"
      >
        <FloatingLabelField
          label="Hari"
          :for="`${idPrefix}-day-${index}`"
          always-float
        >
          <Select
            :model-value="String(schedule.dayOfWeek)"
            :disabled="disabled"
            @update:model-value="
              (val) => emit('update', index, { dayOfWeek: Number(val) })
            "
          >
            <SelectTrigger
              :id="`${idPrefix}-day-${index}`"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="day in 7"
                :key="day"
                :value="String(day)"
              >
                {{ WEEKDAY_NAMES[day % 7] }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>

        <FloatingLabelField
          label="Mulai"
          :for="`${idPrefix}-start-${index}`"
          always-float
        >
          <Input
            :id="`${idPrefix}-start-${index}`"
            type="time"
            :model-value="schedule.startTime"
            :disabled="disabled"
            @update:model-value="
              (val) => emit('update', index, { startTime: String(val) })
            "
          />
        </FloatingLabelField>

        <FloatingLabelField
          label="Selesai"
          :for="`${idPrefix}-end-${index}`"
          always-float
        >
          <Input
            :id="`${idPrefix}-end-${index}`"
            type="time"
            :model-value="schedule.endTime"
            :disabled="disabled"
            @update:model-value="
              (val) => emit('update', index, { endTime: String(val) })
            "
          />
        </FloatingLabelField>

        <FloatingLabelField
          label="Tempat"
          :for="`${idPrefix}-place-${index}`"
          :has-value="Boolean(schedule.place)"
        >
          <Input
            :id="`${idPrefix}-place-${index}`"
            maxlength="100"
            :model-value="schedule.place"
            :disabled="disabled"
            @update:model-value="
              (val) => emit('update', index, { place: String(val) })
            "
          />
        </FloatingLabelField>

        <Button
          type="button"
          variant="ghost"
          size="icon"
          class="mt-1"
          :aria-label="`Hapus jadwal ${index + 1}`"
          :disabled="disabled"
          @click="emit('remove', index)"
        >
          <Trash2 class="size-4" />
        </Button>
      </div>
      <p
        v-if="errors[index]"
        class="text-xs text-destructive"
      >
        {{ errors[index] }}
      </p>
    </div>

    <Button
      type="button"
      variant="outline"
      size="sm"
      :disabled="disabled || schedules.length >= 14"
      @click="emit('add')"
    >
      <Plus class="size-4" />
      Tambah Jadwal
    </Button>
  </section>
</template>
