<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import { PANTUN } from '../data/readings'

const emit = defineEmits<{ done: [] }>()

const READ_FOR_STAMP = 3
const index = ref(0)
const read = ref(1)
const lines = computed(() => PANTUN[index.value] ?? [])

function next() {
  index.value = (index.value + 1) % PANTUN.length
  read.value += 1
  if (read.value === READ_FOR_STAMP) emit('done')
}
</script>

<template>
  <article
    class="pantun"
    aria-labelledby="pantun-title"
  >
    <h3
      id="pantun-title"
      class="tool-title"
    >
      Pantun madrasah
    </h3>
    <p
      class="pantun-text"
      role="status"
    >
      <span
        v-for="line in lines"
        :key="line"
        >{{ line }}
      </span>
    </p>
    <Button
      type="button"
      @click="next"
    >
      Pantun lain
    </Button>
  </article>
</template>
