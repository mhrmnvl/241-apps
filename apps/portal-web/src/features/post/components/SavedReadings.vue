<script setup lang="ts">
import { X } from '@lucide/vue'
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from '@mts241alikhlash/ui/accordion'
import { Button } from '@mts241alikhlash/ui/button'
import { RouterLink } from 'vue-router'
import { useSavedReadings } from '../composables/useSavedReadings'

const { readings, toggle } = useSavedReadings()
</script>

<template>
  <Accordion
    v-if="readings.length"
    type="single"
    collapsible
  >
    <AccordionItem value="saved">
      <AccordionTrigger>
        Bacaan tersimpan ({{ readings.length }})
      </AccordionTrigger>
      <AccordionContent>
        <ul class="rule-list">
          <li
            v-for="reading in readings"
            :key="reading.path"
            class="flex items-center gap-2 py-1"
          >
            <RouterLink
              :to="reading.path"
              class="min-w-0 flex-1 py-1 text-primary hover:underline"
            >
              {{ reading.title }}
            </RouterLink>
            <Button
              variant="ghost"
              size="icon"
              :aria-label="`Hapus ${reading.title} dari bacaan tersimpan`"
              @click="toggle(reading.path, reading.title)"
            >
              <X />
            </Button>
          </li>
        </ul>
        <p class="mt-2 text-xs text-muted-foreground">
          Daftar ini hanya ada di perangkat ini.
        </p>
      </AccordionContent>
    </AccordionItem>
  </Accordion>
</template>
