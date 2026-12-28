<script lang="ts" setup>
import type { CalendarRootEmits, CalendarRootProps, DateValue } from 'reka-ui'
import type { HTMLAttributes, Ref } from 'vue'
import {
  endOfMonth,
  getLocalTimeZone,
  startOfMonth,
  today,
} from '@internationalized/date'
import { reactiveOmit, useVModel } from '@vueuse/core'
import { ChevronLeft, ChevronRight } from '@lucide/vue'
import { CalendarRoot, useDateFormatter, useForwardPropsEmits } from 'reka-ui'
import { createYear, toDate } from 'reka-ui/date'
import { computed, ref } from 'vue'
import { cn } from '@mts241alikhlash/ui/utils'
import { buttonVariants } from '@mts241alikhlash/ui/button'
import CalendarChoices from './CalendarChoices.vue'
import CalendarMonth from './CalendarMonth.vue'
import { CalendarHeader, CalendarNextButton, CalendarPrevButton } from '.'

const YEARS_PER_PAGE = 12
const HEADING = cn(
  buttonVariants({ variant: 'outline' }),
  'h-7 px-2.5 text-control font-medium bg-transparent pointer-events-auto shadow-none',
)
const ARROW = cn(
  buttonVariants({ variant: 'outline' }),
  'size-7 bg-transparent p-0 opacity-50 hover:opacity-100 pointer-events-auto shadow-none disabled:opacity-20 disabled:pointer-events-none',
)

const props = withDefaults(
  defineProps<CalendarRootProps & { class?: HTMLAttributes['class'] }>(),
  { modelValue: undefined, locale: 'id-ID' },
)

const emits = defineEmits<CalendarRootEmits>()

const forwarded = useForwardPropsEmits(
  reactiveOmit(props, 'class', 'placeholder'),
  emits,
)
const placeholder = useVModel(props, 'placeholder', emits, {
  passive: true,
  defaultValue: props.defaultPlaceholder ?? today(getLocalTimeZone()),
}) as Ref<DateValue>

const formatter = useDateFormatter(props.locale)
const view = ref<'day' | 'month' | 'year'>('day')
const firstYear = ref(0)

const months = computed(() =>
  createYear({ dateObj: placeholder.value }).map((month) => ({
    value: month.month,
    label: formatter.custom(toDate(month), { month: 'short' }),
    disabled: isOutside(startOfMonth(month), endOfMonth(month)),
  })),
)
const openYears = computed(() => ({
  first: props.minValue?.year ?? -Infinity,
  last: props.maxValue?.year ?? Infinity,
}))
const years = computed(() =>
  Array.from({ length: YEARS_PER_PAGE }, (_, index) => {
    const year = firstYear.value + index
    return { value: year, label: String(year), disabled: !isYearOpen(year) }
  }),
)
const pages = computed(() => {
  const isMonth = view.value === 'month'
  const { year } = placeholder.value
  return {
    hasPrev: (isMonth ? year : firstYear.value) > openYears.value.first,
    hasNext:
      (isMonth ? year : firstYear.value + YEARS_PER_PAGE - 1) <
      openYears.value.last,
  }
})

function isOutside(first: DateValue, last: DateValue): boolean {
  const { minValue = first, maxValue = last } = props
  return last.compare(minValue) < 0 || first.compare(maxValue) > 0
}

function isYearOpen(year: number): boolean {
  return year >= openYears.value.first && year <= openYears.value.last
}

function showYears() {
  firstYear.value =
    Math.floor(placeholder.value.year / YEARS_PER_PAGE) * YEARS_PER_PAGE
  view.value = 'year'
}

function turnPage(direction: 1 | -1) {
  if (view.value === 'month') {
    placeholder.value = placeholder.value.add({ years: direction })
  } else {
    firstYear.value += direction * YEARS_PER_PAGE
  }
}

function selectMonth(month: number) {
  placeholder.value = placeholder.value.set({ month })
  view.value = 'day'
}

function selectYear(year: number) {
  placeholder.value = placeholder.value.set({ year })
  view.value = 'month'
}
</script>

<template>
  <CalendarRoot
    v-slot="{ grid, weekDays, date }"
    v-bind="forwarded"
    v-model:placeholder="placeholder"
    data-slot="calendar"
    :class="cn('p-3', props.class)"
  >
    <CalendarHeader class="pt-0">
      <nav
        class="flex items-center gap-1 absolute top-0 inset-x-0 justify-between pointer-events-none"
      >
        <template v-if="view === 'day'">
          <CalendarPrevButton class="pointer-events-auto shadow-none" />
          <CalendarNextButton class="pointer-events-auto shadow-none" />
        </template>
        <template v-else>
          <button
            type="button"
            aria-label="Sebelumnya"
            :disabled="!pages.hasPrev"
            :class="ARROW"
            @click="turnPage(-1)"
          >
            <ChevronLeft class="size-[var(--icon-control,0.875rem)]" />
          </button>
          <button
            type="button"
            aria-label="Berikutnya"
            :disabled="!pages.hasNext"
            :class="ARROW"
            @click="turnPage(1)"
          >
            <ChevronRight class="size-[var(--icon-control,0.875rem)]" />
          </button>
        </template>
      </nav>

      <div
        data-slot="calendar-heading"
        class="flex items-center gap-1"
      >
        <button
          v-if="view === 'day'"
          type="button"
          :class="HEADING"
          @click="view = 'month'"
        >
          {{ formatter.custom(toDate(date), { month: 'long' }) }}
        </button>
        <span
          v-if="view === 'year'"
          class="text-control font-medium"
        >
          {{ firstYear }} – {{ firstYear + YEARS_PER_PAGE - 1 }}
        </span>
        <button
          v-else
          type="button"
          :class="HEADING"
          @click="showYears"
        >
          {{ date.year }}
        </button>
      </div>
    </CalendarHeader>
    <div class="border-b border-border/80 my-2" />

    <CalendarChoices
      v-if="view === 'month'"
      :choices="months"
      :selected="date.month"
      @select="selectMonth"
    />
    <CalendarChoices
      v-else-if="view === 'year'"
      :choices="years"
      :selected="date.year"
      @select="selectYear"
    />
    <div
      v-else
      class="flex flex-col gap-y-4 mt-4 sm:flex-row sm:gap-x-4 sm:gap-y-0"
    >
      <CalendarMonth
        v-for="month in grid"
        :key="month.value.toString()"
        :month="month"
        :week-days="weekDays"
      />
    </div>
  </CalendarRoot>
</template>
