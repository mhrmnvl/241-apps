<script setup lang="ts">
import type { PrimitiveProps } from 'reka-ui'
import type { HTMLAttributes } from 'vue'
import type { BadgeVariants } from '.'
import { reactiveOmit } from '@vueuse/core'
import { CircleAlert, CircleCheck, CircleDot, Clock } from '@lucide/vue'
import { cn } from '@mts241alikhlash/ui/utils'
import { Primitive } from 'reka-ui'
import { computed } from 'vue'
import { badgeVariants } from '.'

const props = defineProps<
  PrimitiveProps & {
    variant?: BadgeVariants['variant']
    class?: HTMLAttributes['class']
  }
>()

const ICONS = {
  success: CircleCheck,
  warning: Clock,
  info: CircleDot,
  destructive: CircleAlert,
}

const icon = computed(() =>
  props.variant && props.variant in ICONS
    ? ICONS[props.variant as keyof typeof ICONS]
    : undefined,
)

const delegatedProps = reactiveOmit(props, 'class')
</script>

<template>
  <Primitive
    data-slot="badge"
    :data-variant="variant"
    :class="cn(badgeVariants({ variant }), props.class)"
    v-bind="delegatedProps"
  >
    <component
      :is="icon"
      v-if="icon"
      aria-hidden="true"
      class="has-[~svg]:hidden"
    />
    <slot />
  </Primitive>
</template>
