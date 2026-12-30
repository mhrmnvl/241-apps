<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { CARD_THEMES } from '../data/cardThemes'

const theme = defineModel<string>({ required: true })
</script>

<template>
  <div class="explorer-tabs">
    <Button
      v-for="{ name } in CARD_THEMES"
      :key="name"
      :variant="name === theme ? 'default' : 'outline'"
      type="button"
      :aria-pressed="name === theme"
      @click="theme = name"
    >
      {{ name }}
    </Button>
  </div>
</template>
