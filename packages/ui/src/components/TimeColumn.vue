<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { cn } from '@mts241alikhlash/ui/utils'

const props = defineProps<{ label: string; count: number; selected?: string }>()

const emit = defineEmits<{ select: [value: string] }>()

const options = Array.from({ length: props.count }, (_, index) =>
  String(index).padStart(2, '0'),
)
const list = ref<HTMLElement | null>(null)

watch(
  () => props.selected,
  async () => {
    await nextTick()
    list.value
      ?.querySelector('[data-selected="true"]')
      ?.scrollIntoView({ block: 'center' })
  },
  { immediate: true },
)
</script>

<template>
  <div class="w-16">
    <p class="pb-1 text-center text-xs font-medium text-muted-foreground">
      {{ label }}
    </p>
    <div
      ref="list"
      class="flex max-h-52 flex-col gap-0.5 overflow-y-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
    >
      <button
        v-for="option in options"
        :key="option"
        type="button"
        :data-selected="option === selected"
        :class="
          cn(
            'h-7 w-full shrink-0 rounded-md text-center text-control tabular-nums outline-none focus-visible:ring-0 transition-colors',
            option === selected
              ? 'bg-primary/10 text-primary font-medium'
              : 'hover:bg-muted hover:text-foreground focus-visible:bg-muted focus-visible:text-foreground',
          )
        "
        @click="emit('select', option)"
      >
        {{ option }}
      </button>
    </div>
  </div>
</template>
