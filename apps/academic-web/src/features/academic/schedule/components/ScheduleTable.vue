<script setup lang="ts">
import { formatTime } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import { appliesOn, buildSlotOverlay } from '../logic/scheduleSheet'
import type {
  ScheduleClassroom,
  ScheduleDay,
  ScheduleLesson,
  ScheduleLessonMap,
  ScheduleTimeSlot,
} from '../types'

const props = defineProps<{
  isPersonal: boolean
  user: { username?: string } | null
  selectedClassroom: ScheduleClassroom | undefined
  sortedTimeSlots: ScheduleTimeSlot[]
  days: ScheduleDay[]
  lessonMap: ScheduleLessonMap
}>()

const { hasPermission } = useAuthSession()
const isStudent = computed(
  () => hasPermission('students.read-own') && !hasPermission('students.read'),
)

const gridCols = computed(() => `auto auto repeat(${props.days.length}, 1fr)`)
const overlayResult = computed(() =>
  buildSlotOverlay(props.sortedTimeSlots, props.days),
)
const overlayMap = computed(() => overlayResult.value.overlay)
const displaySlots = computed(() =>
  props.sortedTimeSlots.filter(
    (ts) => !overlayResult.value.absorbed.has(ts.id),
  ),
)

function lessonSubtitle(lesson: ScheduleLesson): string | null {
  const teacher = lesson.employee?.user?.profile?.name ?? null
  if (isStudent.value) return teacher
  if (props.isPersonal) {
    return lesson.classroom?.code ?? lesson.classroom?.name ?? null
  }
  return teacher
}

function formatPukul(start: string, end: string): string {
  return `${formatTime(start)} - ${formatTime(end)}`
}
</script>

<template>
  <div class="overflow-x-auto rounded-md border bg-background">
    <div
      class="schedule-grid min-w-[680px]"
      :style="{ display: 'grid', gridTemplateColumns: gridCols }"
    >
      <div class="cell header-cell">Pukul</div>
      <div class="cell header-cell">Jam</div>
      <div
        v-for="(day, i) in days"
        :key="`h-${day.value}`"
        class="cell header-cell"
        :class="{ 'border-r-0': i === days.length - 1 }"
      >
        {{ day.label }}
      </div>

      <div
        v-for="(ts, idx) in displaySlots"
        :key="ts.id"
        class="schedule-row"
      >
        <template v-if="ts.isLesson === false">
          <div class="cell break-cell">
            {{ formatPukul(ts.startTime, ts.endTime) }}
          </div>
          <div class="cell break-cell font-semibold">
            {{ formatEntityName(ts.name) }}
          </div>
          <div
            v-if="!ts.days?.length"
            class="cell break-cell border-r-0 italic text-muted-foreground"
            :style="{ gridColumn: `span ${days.length}` }"
          >
            {{ formatEntityName(ts.name) }}
          </div>
          <template v-else>
            <div
              v-for="(day, i) in days"
              :key="`b-${day.value}`"
              class="cell break-cell italic text-muted-foreground"
              :class="{ 'border-r-0': i === days.length - 1 }"
            >
              <template v-if="appliesOn(ts, day.value)">
                {{ formatEntityName(ts.name) }}
              </template>
            </div>
          </template>
        </template>

        <template v-else>
          <div
            class="cell lesson-cell"
            :class="idx % 2 === 1 ? 'stripe' : ''"
          >
            {{ formatPukul(ts.startTime, ts.endTime) }}
          </div>
          <div
            class="cell lesson-cell text-sm"
            :class="idx % 2 === 1 ? 'stripe' : ''"
          >
            {{ formatEntityName(ts.name) }}
          </div>
          <div
            v-for="(day, i) in days"
            :key="`l-${day.value}`"
            class="cell lesson-cell"
            :class="[
              idx % 2 === 1 ? 'stripe' : '',
              { 'border-r-0': i === days.length - 1 },
              { 'overlay-cell': Boolean(overlayMap[ts.id]?.[day.value]) },
            ]"
          >
            <span
              v-if="overlayMap[ts.id]?.[day.value]"
              class="text-xs font-semibold italic"
            >
              {{ formatEntityName(overlayMap[ts.id]?.[day.value]?.name ?? '') }}
            </span>

            <template v-else-if="lessonMap[ts.id]?.[day.value]">
              <p class="text-xs leading-tight font-medium text-foreground">
                {{ lessonMap[ts.id]?.[day.value]?.subject?.name ?? '–' }}
              </p>
              <p
                v-if="lessonSubtitle(lessonMap[ts.id]![day.value]!)"
                class="mt-0.5 truncate text-xs text-muted-foreground"
              >
                {{ lessonSubtitle(lessonMap[ts.id]![day.value]!) }}
              </p>
            </template>

            <span
              v-else
              class="text-muted-foreground/20 select-none"
            >
              –
            </span>
          </div>
        </template>
      </div>
    </div>
  </div>
</template>

<style scoped>
.cell {
  padding: 0.25rem 0.375rem;
  text-align: center;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-direction: column;
  font-size: var(--text-xs);
  font-weight: 500;
  color: var(--muted-foreground);
  border-bottom: 1px solid var(--border);
  border-right: 1px solid var(--border);
}
.header-cell {
  background: var(--muted);
  color: var(--muted-foreground);
  font-weight: 600;
  padding: 0.375rem;
}
.break-cell {
  background: rgb(255 251 235 / 0.6);
}
:is(.dark) .break-cell {
  background: rgb(69 26 3 / 0.2);
}
.overlay-cell {
  background: rgb(255 251 235 / 0.4);
}
:is(.dark) .overlay-cell {
  background: rgb(69 26 3 / 0.15);
}
.stripe {
  background: color-mix(in oklch, var(--muted) 30%, transparent);
}
.schedule-row {
  display: contents;
}
.schedule-row:last-child > .cell {
  border-bottom: none;
}
</style>
