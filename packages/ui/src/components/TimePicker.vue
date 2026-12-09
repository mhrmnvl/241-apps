<script setup lang="ts">
import type { HTMLAttributes } from 'vue'
import { computed, nextTick, ref, watch } from 'vue'
import { Time } from '@internationalized/date'
import { Clock } from '@lucide/vue'
import { TimeFieldInput, TimeFieldRoot, type TimeValue } from 'reka-ui'
import {
  Popover,
  PopoverAnchor,
  PopoverContent,
} from '@mts241alikhlash/ui/popover'
import { cn } from '@mts241alikhlash/ui/utils'

defineOptions({
  inheritAttrs: false,
})

const props = withDefaults(
  defineProps<{
    modelValue: string
    id?: string
    disabled?: boolean
    class?: HTMLAttributes['class']
  }>(),
  {
    disabled: false,
    class: undefined,
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

const HOURS = Array.from({ length: 24 }, (_, idx) =>
  String(idx).padStart(2, '0'),
)
const MINUTES = Array.from({ length: 60 }, (_, idx) =>
  String(idx).padStart(2, '0'),
)
const DEFAULT_PLACEHOLDER = new Time(8, 0)

const isOpen = ref(false)
const rootRef = ref<HTMLElement | null>(null)
const hoursListRef = ref<HTMLElement | null>(null)
const minutesListRef = ref<HTMLElement | null>(null)

const parsedParts = computed(() => {
  const match = /^([01]\d|2[0-3]):([0-5]\d)/.exec(props.modelValue.trim())
  const hour = match?.[1]
  const minute = match?.[2]
  if (!hour || !minute) return null
  return {
    hour,
    minute,
    hourNum: Number(hour),
    minuteNum: Number(minute),
  }
})

const timeValue = computed<TimeValue | null>(() => {
  if (!parsedParts.value) return null
  return new Time(parsedParts.value.hourNum, parsedParts.value.minuteNum)
})

function formatHm(hour: number, minute: number): string {
  return `${String(hour).padStart(2, '0')}:${String(minute).padStart(2, '0')}`
}

function focusHourSegment() {
  rootRef.value
    ?.querySelector<HTMLElement>('[data-reka-time-field-segment="hour"]')
    ?.focus()
}

function onRootClick(event: MouseEvent) {
  if (props.disabled) return
  const target = event.target
  const clickedEditable =
    target instanceof HTMLElement &&
    target.closest(
      '[data-reka-time-field-segment="hour"], [data-reka-time-field-segment="minute"]',
    )
  if (clickedEditable) {
    isOpen.value = true
    return
  }
  isOpen.value = !isOpen.value
  if (isOpen.value) {
    focusHourSegment()
  }
}

function togglePopover() {
  if (props.disabled) return
  isOpen.value = !isOpen.value
  if (isOpen.value) {
    focusHourSegment()
  }
}

function onInteractOutside(event: Event) {
  const target = event.target
  if (target instanceof Node && rootRef.value?.contains(target)) {
    event.preventDefault()
  }
}

function onFieldUpdate(next: TimeValue | undefined) {
  if (!next) {
    emit('update:modelValue', '')
    return
  }
  emit('update:modelValue', formatHm(next.hour, next.minute))
}

function selectHour(hour: string) {
  const minute = parsedParts.value?.minute ?? '00'
  emit('update:modelValue', `${hour}:${minute}`)
}

function selectMinute(minute: string) {
  const hour = parsedParts.value?.hour ?? '08'
  emit('update:modelValue', `${hour}:${minute}`)
  isOpen.value = false
}

async function scrollSelectedIntoView() {
  await nextTick()
  hoursListRef.value
    ?.querySelector<HTMLElement>('[data-selected="true"]')
    ?.scrollIntoView({ block: 'center' })
  minutesListRef.value
    ?.querySelector<HTMLElement>('[data-selected="true"]')
    ?.scrollIntoView({ block: 'center' })
}

watch(isOpen, (open) => {
  if (open) void scrollSelectedIntoView()
})

watch(parsedParts, () => {
  if (isOpen.value) void scrollSelectedIntoView()
})
</script>

<template>
  <div
    ref="rootRef"
    class="w-full"
  >
    <Popover v-model:open="isOpen">
      <PopoverAnchor as-child>
        <TimeFieldRoot
          :id="id"
          v-slot="{ segments }"
          v-bind="$attrs"
          :model-value="timeValue"
          :default-placeholder="DEFAULT_PLACEHOLDER"
          :hour-cycle="24"
          granularity="minute"
          locale="en-GB"
          :disabled="disabled"
          data-slot="time-picker"
          :data-state="isOpen ? 'open' : 'closed'"
          :class="
            cn(
              'bg-transparent dark:bg-input/30 border-input focus-within:border-ring data-[state=open]:border-ring aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 flex h-[var(--control-h-md,2rem)] w-full cursor-pointer items-center justify-between rounded-md border px-2 text-control tabular-nums transition-colors data-[disabled]:pointer-events-none data-[disabled]:opacity-50',
              props.class,
            )
          "
          @click="onRootClick"
          @keydown.escape="isOpen = false"
          @update:model-value="onFieldUpdate"
        >
          <div class="flex items-center">
            <template
              v-for="item in segments"
              :key="item.part"
            >
              <TimeFieldInput
                v-if="item.part === 'literal'"
                :part="item.part"
                class="px-0.5 text-muted-foreground select-none"
              >
                {{ item.value }}
              </TimeFieldInput>
              <TimeFieldInput
                v-else
                :part="item.part"
                class="cursor-text rounded px-0.5 py-0.5 outline-none focus:bg-accent focus:text-accent-foreground data-[placeholder]:text-muted-foreground"
              >
                {{ item.value }}
              </TimeFieldInput>
            </template>
          </div>

          <button
            type="button"
            :disabled="disabled"
            aria-label="Pilih jam"
            :aria-expanded="isOpen"
            class="ml-auto inline-flex items-center justify-center rounded !p-0.5 text-muted-foreground hover:bg-muted hover:text-foreground focus-visible:bg-muted focus-visible:text-foreground focus-visible:ring-0 outline-none disabled:pointer-events-none"
            @click.stop="togglePopover"
          >
            <Clock class="size-[var(--icon-control,0.875rem)] shrink-0" />
          </button>
        </TimeFieldRoot>
      </PopoverAnchor>

      <PopoverContent
        class="w-auto p-2"
        align="start"
        @open-auto-focus.prevent
        @interact-outside="onInteractOutside"
      >
        <div class="grid grid-cols-2 divide-x divide-border">
          <div class="w-16 pr-2">
            <p
              class="pb-1 text-center text-xs font-medium text-muted-foreground"
            >
              Jam
            </p>
            <div
              ref="hoursListRef"
              class="flex max-h-52 flex-col gap-0.5 overflow-y-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
            >
              <button
                v-for="hour in HOURS"
                :key="hour"
                type="button"
                :data-selected="parsedParts?.hour === hour"
                :class="
                  cn(
                    'h-7 w-full shrink-0 rounded-md text-center text-control tabular-nums outline-none focus-visible:ring-0 transition-colors',
                    parsedParts?.hour === hour
                      ? 'bg-primary/10 text-primary font-medium'
                      : 'hover:bg-muted hover:text-foreground focus-visible:bg-muted focus-visible:text-foreground',
                  )
                "
                @click="selectHour(hour)"
              >
                {{ hour }}
              </button>
            </div>
          </div>

          <div class="w-16 pl-2">
            <p
              class="pb-1 text-center text-xs font-medium text-muted-foreground"
            >
              Menit
            </p>
            <div
              ref="minutesListRef"
              class="flex max-h-52 flex-col gap-0.5 overflow-y-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
            >
              <button
                v-for="minute in MINUTES"
                :key="minute"
                type="button"
                :data-selected="parsedParts?.minute === minute"
                :class="
                  cn(
                    'h-7 w-full shrink-0 rounded-md text-center text-control tabular-nums outline-none focus-visible:ring-0 transition-colors',
                    parsedParts?.minute === minute
                      ? 'bg-primary/10 text-primary font-medium'
                      : 'hover:bg-muted hover:text-foreground focus-visible:bg-muted focus-visible:text-foreground',
                  )
                "
                @click="selectMinute(minute)"
              >
                {{ minute }}
              </button>
            </div>
          </div>
        </div>
      </PopoverContent>
    </Popover>
  </div>
</template>
