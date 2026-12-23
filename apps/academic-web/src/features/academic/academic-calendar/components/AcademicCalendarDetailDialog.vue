<script setup lang="ts">
import { formatDateRange } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { Pencil } from '@lucide/vue'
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
import { useCalendarFormat } from '../composables/useCalendarFormat'
import type { CalendarEventData } from '../types'

const props = withDefaults(
  defineProps<{
    open: boolean
    event: CalendarEventData | null
    canManage?: boolean
  }>(),
  { canManage: false },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  edit: [event: CalendarEventData]
}>()

const { formatHourRange, formatEventType } = useCalendarFormat()

const eventTypeLabel = computed(() => {
  if (!props.event) return 'Agenda'
  if (props.event.type?.name) return props.event.type.name
  if (props.event.typeId) return formatEventType(props.event.typeId)
  return 'Agenda'
})

const dateRangeLabel = computed(() => {
  if (!props.event) return '-'
  return formatDateRange(props.event.startDate, props.event.endDate, 'long')
})

const timeRangeLabel = computed(() => {
  if (!props.event) return null
  return formatHourRange(props.event.startTime, props.event.endTime)
})

function handleEdit() {
  if (!props.event) return
  emit('edit', props.event)
  emit('update:open', false)
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="(val) => emit('update:open', val)"
  >
    <DialogContent class="flex flex-col gap-0 overflow-hidden p-0 sm:max-w-md">
      <DialogHeader standard>
        <DialogTitle>Detail Agenda</DialogTitle>
        <DialogDescription>
          Detail agenda akademik yang dipilih.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4 text-xs">
        <div class="flex items-start gap-2">
          <span
            class="w-[115px] shrink-0 leading-5 font-medium text-foreground"
          >
            Nama Kegiatan
          </span>
          <span class="shrink-0 leading-5 font-medium text-foreground">:</span>
          <span
            class="min-w-0 flex-1 leading-5 font-semibold break-words text-foreground"
          >
            {{ event?.title || '-' }}
          </span>
        </div>

        <div class="flex items-start gap-2">
          <span
            class="w-[115px] shrink-0 leading-5 font-medium text-foreground"
          >
            Kategori
          </span>
          <span class="shrink-0 leading-5 font-medium text-foreground">:</span>
          <span
            class="min-w-0 flex-1 leading-5 font-medium break-words text-foreground"
          >
            {{ eventTypeLabel }}
          </span>
        </div>

        <div class="flex items-start gap-2">
          <span
            class="w-[115px] shrink-0 leading-5 font-medium text-foreground"
          >
            Tanggal Kegiatan
          </span>
          <span class="shrink-0 leading-5 font-medium text-foreground">:</span>
          <span
            class="min-w-0 flex-1 leading-5 font-medium break-words text-foreground"
          >
            {{ dateRangeLabel }}
          </span>
        </div>

        <div class="flex items-start gap-2">
          <span
            class="w-[115px] shrink-0 leading-5 font-medium text-foreground"
          >
            Waktu Kegiatan
          </span>
          <span class="shrink-0 leading-5 font-medium text-foreground">:</span>
          <span
            class="min-w-0 flex-1 leading-5 font-medium break-words text-foreground"
          >
            {{ timeRangeLabel ? `${timeRangeLabel} WIB` : 'Sepanjang hari' }}
          </span>
        </div>

        <div class="flex items-start gap-2">
          <span
            class="w-[115px] shrink-0 leading-5 font-medium text-foreground"
          >
            Deskripsi
          </span>
          <span class="shrink-0 leading-5 font-medium text-foreground">:</span>
          <span
            class="min-w-0 flex-1 leading-5 font-medium break-words whitespace-pre-wrap text-foreground"
          >
            {{ event?.description || '-' }}
          </span>
        </div>
      </DialogBody>

      <DialogFooter
        v-if="canManage"
        standard
      >
        <Button
          type="button"
          size="sm"
          @click="handleEdit"
        >
          <Pencil class="size-3.5" />
          Edit Agenda
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
