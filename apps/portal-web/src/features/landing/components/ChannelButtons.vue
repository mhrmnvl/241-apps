<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import type { questionChannels } from '../utils/questionLinks'

defineProps<{ channels: ReturnType<typeof questionChannels> }>()

const emit = defineEmits<{ choose: [event: MouseEvent] }>()
</script>

<template>
  <div class="ask-actions">
    <Button
      v-for="channel in channels"
      :key="channel.label"
      as="a"
      :href="channel.href ?? undefined"
      target="_blank"
      rel="noopener noreferrer"
      @click="emit('choose', $event)"
    >
      {{ channel.label }}
    </Button>
  </div>
</template>
