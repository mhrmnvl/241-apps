<script setup lang="ts">
import { Minus, Plus } from '@lucide/vue'
</script>

<template>
  <Plus
    data-slot="accordion-trigger-icon"
    class="pointer-events-none shrink-0 group-aria-expanded/accordion-trigger:hidden"
    aria-hidden="true"
  />
  <Minus
    data-slot="accordion-trigger-icon"
    class="pointer-events-none hidden shrink-0 group-aria-expanded/accordion-trigger:inline"
    aria-hidden="true"
  />
</template>
