<script setup lang="ts">
import { useLanterns } from '../composables/useLanterns'

const { notice } = useLanterns()
</script>

<template>
  <p
    class="lantern-notice"
    :class="{ 'lantern-notice--shown': notice }"
    role="status"
  >
    {{ notice }}
  </p>
</template>
