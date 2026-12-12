<script setup lang="ts">
import { computed, ref, toRef } from 'vue'
import { History } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from '@mts241alikhlash/ui/popover'
import { formatIndonesianDateTime, formatJakartaTime } from '@/shared/date'
import { useDailyAttendanceDetail } from '../composables/useEmployeeAttendance'
import { DAY_STATUS_LABEL } from '../labels'
import type { PresenceCorrection, PresenceDayStatus } from '../types'

const props = defineProps<{ recordId: string }>()
const open = ref(false)
const detailQuery = useDailyAttendanceDetail(toRef(props, 'recordId'), open)
const corrections = computed(() => detailQuery.data.value?.corrections ?? [])

const FIELD_LABEL: Record<PresenceCorrection['field'], string> = {
  checkInAt: 'Jam masuk',
  checkOutAt: 'Jam pulang',
  status: 'Status',
  note: 'Catatan',
}

function display(
  field: PresenceCorrection['field'],
  value: string | null | undefined,
): string {
  if (value === null || value === undefined) return '-'
  if (field === 'status') {
    return DAY_STATUS_LABEL[value as PresenceDayStatus] ?? value
  }
  if (field === 'checkInAt' || field === 'checkOutAt') {
    return formatJakartaTime(value)
  }
  return value
}
</script>

<template>
  <Popover v-model:open="open">
    <PopoverTrigger as-child>
      <Button
        variant="ghost"
        size="sm"
        class="text-warning"
      >
        <History class="h-3.5 w-3.5" />
        Dikoreksi
      </Button>
    </PopoverTrigger>

    <PopoverContent class="w-96">
      <p class="mb-3 text-sm font-medium">Riwayat koreksi</p>

      <ol
        v-if="corrections.length > 0"
        class="space-y-3 text-sm"
      >
        <li
          v-for="correction in corrections"
          :key="correction.id"
          class="border-l-2 pl-3"
        >
          <p class="font-medium">{{ FIELD_LABEL[correction.field] }}</p>
          <p class="text-muted-foreground">
            {{ display(correction.field, correction.previousValue) }}
            →
            <span class="text-foreground">
              {{ display(correction.field, correction.newValue) }}
            </span>
          </p>
          <p class="mt-1 italic">“{{ correction.reason }}”</p>
          <p class="text-xs text-muted-foreground">
            {{ correction.actor.displayName ?? 'Tidak diketahui' }} ·
            {{ formatIndonesianDateTime(correction.createdAt) }}
          </p>
        </li>
      </ol>

      <p
        v-else
        class="text-sm text-muted-foreground"
      >
        {{ detailQuery.isPending.value ? 'Memuat…' : 'Belum ada riwayat.' }}
      </p>
    </PopoverContent>
  </Popover>
</template>
