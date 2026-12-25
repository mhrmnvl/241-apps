<script setup lang="ts">
import {
  formatAction,
  type DateValue,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'

type TrailAction = [verb: string, name?: string | null, at?: DateValue]

const props = defineProps<{ actions: TrailAction[] }>()

const lines = computed(() =>
  props.actions.map((action) => formatAction(...action)).filter(Boolean),
)
</script>

<template>
  <p
    v-if="lines.length > 0"
    class="text-control text-muted-foreground"
  >
    {{ lines.join(' · ') }}
  </p>
</template>
