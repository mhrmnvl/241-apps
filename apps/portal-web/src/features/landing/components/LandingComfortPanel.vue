<script setup lang="ts">
import { PersonStanding } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from '@mts241alikhlash/ui/popover'
import { useComfort } from '../composables/useComfort'
import ComfortChoices from './ComfortChoices.vue'

useComfort()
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
      side="bottom"
      align="end"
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
