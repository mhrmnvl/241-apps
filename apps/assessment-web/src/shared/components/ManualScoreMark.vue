<script setup lang="ts">
import { Pencil } from '@lucide/vue'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'

defineProps<{ score: string; original: string }>()
</script>

<template>
  <span class="relative inline-block">
    {{ score }}
    <TooltipProvider :delay-duration="200">
      <Tooltip>
        <TooltipTrigger as-child>
          <span
            class="absolute top-1/2 left-full ml-1 -translate-y-1/2 text-muted-foreground"
            aria-label="Nilai diubah"
          >
            <Pencil class="size-3" />
          </span>
        </TooltipTrigger>
        <TooltipContent side="top">
          Nilai diubah. Nilai asli: {{ original }}.
        </TooltipContent>
      </Tooltip>
    </TooltipProvider>
  </span>
</template>
