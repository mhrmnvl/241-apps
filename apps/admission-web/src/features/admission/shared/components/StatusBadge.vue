<script setup lang="ts">
import { computed } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { STATUS_BADGE_VARIANTS, STATUS_LABELS } from '../constants'
import type { AdmissionStatus } from '../types'

const props = defineProps<{ status: AdmissionStatus }>()

const label = computed(() => STATUS_LABELS[props.status])
const variant = computed(() => STATUS_BADGE_VARIANTS[props.status])
</script>

<template>
  <Badge :variant="variant">{{ label }}</Badge>
</template>
