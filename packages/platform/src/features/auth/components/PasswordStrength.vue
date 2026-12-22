<script setup lang="ts">
import { computed } from 'vue'
import { passwordLength } from '../passwordPolicy'

const props = defineProps<{ password: string; error?: string }>()
const length = computed(() => passwordLength(props.password))
</script>

<template>
  <p
    v-if="error"
    role="alert"
    class="text-sm text-destructive"
  >
    {{ error }}
  </p>
  <p
    v-else
    aria-live="polite"
    class="text-xs text-muted-foreground"
  >
    {{ length < 12 ? 'Terlalu pendek' : length < 16 ? 'Cukup' : 'Kuat' }} ·
    {{ length }} karakter
  </p>
</template>
