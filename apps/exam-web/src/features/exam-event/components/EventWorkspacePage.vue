<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { examTypeLabel } from '@/features/exam-shared/examType'
import { formatDateRange } from '@mts241alikhlash/web-shared/utils/format'
import { eventStatusLabel, eventStatusVariant } from '../types'
import type { ExamEvent } from '../types'

defineProps<{
  title: string
  backLabel?: string
  hideEventMeta?: boolean
  events: ExamEvent[]
  event: ExamEvent | null
  loading: boolean
  loadFailed: boolean
}>()

defineEmits<{
  select: [id: string]
  retry: []
  back: []
}>()
</script>

<template>
  <PageCard
    :title="title"
    :back-label="backLabel ? backLabel : undefined"
    @back="$emit('back')"
  >
    <template #actions>
      <slot name="actions" />
    </template>

    <div class="flex flex-wrap items-end gap-3">
      <FloatingLabelField
        v-if="!backLabel"
        label="Periode Ujian"
        for="event-workspace-select"
        class="w-fit min-w-44 max-w-64"
        floating
      >
        <Select
          :model-value="event?.id ?? ''"
          @update:model-value="(value) => $emit('select', String(value))"
        >
          <SelectTrigger
            id="event-workspace-select"
            class="w-full"
          >
            <SelectValue placeholder="Pilih periode ujian" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="item in events"
              :key="item.id"
              :value="item.id"
            >
              {{ item.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>
      <template v-if="event && !hideEventMeta">
        <Badge :variant="eventStatusVariant(event.status)">
          {{ eventStatusLabel(event.status) }}
        </Badge>
        <Badge variant="outline">{{ examTypeLabel(event.type) }}</Badge>
        <span class="text-control text-muted-foreground">
          {{ formatDateRange(event.startsAt, event.endsAt) }}
        </span>
      </template>
    </div>

    <ServiceUnavailable
      v-if="loadFailed"
      subject="Periode ujian"
      message="Terjadi gangguan saat mengambil data."
      :retry="() => $emit('retry')"
    />
    <p
      v-else-if="!loading && !event"
      class="text-control text-muted-foreground"
    >
      Belum ada periode ujian.
    </p>
    <slot v-else-if="event" />
  </PageCard>
</template>
