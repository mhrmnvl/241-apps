<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import RowHints from '@/shared/components/RowHints.vue'
import { CARD_THEMES } from '../data/cardThemes'

const theme = defineModel<string>({ required: true })
</script>

<template>
  <div class="explorer-tabs sliding-row">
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
    <RowHints />
  </div>
</template>
