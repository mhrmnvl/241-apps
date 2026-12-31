<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { stampHref } from '@/features/landing/data/landingSections'
import { STAMPS } from '../data/stamps'

const props = defineProps<{ earned: string[]; isFull: boolean }>()
const emit = defineEmits<{ startOver: [] }>()

const nextStamp = computed(() =>
  STAMPS.find(({ id }) => !props.earned.includes(id)),
)
</script>

<template>
  <header
    id="passport"
    class="passport"
  >
    <div class="passport-words">
      <h2 class="passport-title">Paspor jelajah</h2>
      <p class="passport-lead">
        Alat belajar dan permainan untuk siapa saja. Selesaikan satu, dapat satu
        cap.
      </p>
      <p
        class="passport-count"
        role="status"
      >
        <template v-if="isFull">
          Paspormu penuh. Kartu namamu sekarang berbintang.
        </template>
        <template v-else>
          {{ earned.length }} dari {{ STAMPS.length }} cap. Berikutnya:
          {{ nextStamp?.task.toLowerCase() }}.
        </template>
      </p>
      <Button
        v-if="earned.length > 0"
        variant="outline"
        type="button"
        @click="emit('startOver')"
      >
        Kosongkan paspor
      </Button>
    </div>
    <ul class="stamps">
      <li
        v-for="stamp in STAMPS"
        :key="stamp.id"
      >
        <RouterLink
          :to="stampHref(stamp.id)"
          class="stamp"
          :class="{ 'stamp--earned': earned.includes(stamp.id) }"
          :aria-label="`${stamp.label}, ${earned.includes(stamp.id) ? 'sudah dicap' : stamp.task}`"
        >
          {{ stamp.label }}
        </RouterLink>
      </li>
    </ul>
  </header>
</template>
