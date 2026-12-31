<script setup lang="ts">
import { PersonStanding } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from '@mts241alikhlash/ui/popover'
import { useComfort } from '../composables/useComfort'
import { providePageReader } from '../composables/usePageReader'
import ComfortChoices from './ComfortChoices.vue'

useComfort()
providePageReader()
</script>

<template>
  <Popover>
    <PopoverTrigger as-child>
      <Button
        type="button"
        variant="outline"
        size="icon"
        class="comfort-opener marker-icon"
        aria-label="Kenyamanan membaca"
      >
        <PersonStanding aria-hidden="true" />
      </Button>
    </PopoverTrigger>
    <PopoverContent
      class="comfort-panel"
      side="top"
      align="end"
      :side-offset="12"
      :collision-padding="8"
      aria-labelledby="comfort-title"
    >
      <p
        id="comfort-title"
        class="font-semibold"
      >
        Kenyamanan membaca
      </p>
      <ComfortChoices />
    </PopoverContent>
  </Popover>
</template>
