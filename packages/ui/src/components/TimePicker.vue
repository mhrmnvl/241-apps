<script setup lang="ts">
import type { HTMLAttributes } from 'vue'
import { computed, ref } from 'vue'
import { Time } from '@internationalized/date'
import { Clock } from '@lucide/vue'
import { TimeFieldInput, TimeFieldRoot, type TimeValue } from 'reka-ui'
import {
  Popover,
  PopoverAnchor,
  PopoverContent,
} from '@mts241alikhlash/ui/popover'
import { cn } from '@mts241alikhlash/ui/utils'
import TimeColumn from './TimeColumn.vue'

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

const DEFAULT_PLACEHOLDER = new Time(8, 0)

const isOpen = ref(false)
const rootRef = ref<HTMLElement | null>(null)

const parts = computed(() =>
  /^([01]\d|2[0-3]):([0-5]\d)/.exec(props.modelValue.trim())?.slice(1),
)

const timeValue = computed<TimeValue | null>(() =>
  parts.value ? new Time(Number(parts.value[0]), Number(parts.value[1])) : null,
)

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
  emit('update:modelValue', next ? next.toString().slice(0, 5) : '')
}

function selectHour(hour: string) {
  emit('update:modelValue', `${hour}:${parts.value?.[1] ?? '00'}`)
}

function selectMinute(minute: string) {
  emit('update:modelValue', `${parts.value?.[0] ?? '08'}:${minute}`)
  isOpen.value = false
}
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
          <TimeColumn
            class="pr-2"
            label="Jam"
            :count="24"
            :selected="parts?.[0]"
            @select="selectHour"
          />
          <TimeColumn
            class="pl-2"
            label="Menit"
            :count="60"
            :selected="parts?.[1]"
            @select="selectMinute"
          />
        </div>
      </PopoverContent>
    </Popover>
  </div>
</template>
