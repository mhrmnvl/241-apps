<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { toggled } from '@/shared/utils/toggled'
import { COMFORT_CHOICES, useComfort } from '../composables/useComfort'
import { usePageReader } from '../composables/usePageReader'

const emit = defineEmits<{ read: [] }>()

const { chosen } = useComfort()
const { isSpeaking, languages, readPart, stop } = usePageReader()

function toggleReading() {
  if (isSpeaking.value) {
    stop()
    return
  }
  readPart()
  emit('read')
}
</script>

<template>
  <div class="comfort-choices">
    <label
      v-for="choice in COMFORT_CHOICES"
      :key="choice.id"
      class="checklist-item"
    >
      <Checkbox
        :model-value="chosen.includes(choice.id)"
        @update:model-value="chosen = toggled(chosen, choice.id)"
      />
      {{ choice.label }}
    </label>
    <Button
      v-if="languages.includes('id')"
      type="button"
      @click="toggleReading"
    >
      {{ isSpeaking ? 'Berhenti membaca' : 'Bacakan bagian ini' }}
    </Button>
  </div>
</template>
