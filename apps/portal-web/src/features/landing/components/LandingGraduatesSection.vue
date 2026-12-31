<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import { NEXT_SCHOOLS } from '../data/sampleWorks'
import LandingSectionHead from './LandingSectionHead.vue'

const activeId = ref('aliyah')
const active = computed(() =>
  NEXT_SCHOOLS.find(({ id }) => id === activeId.value),
)
</script>

<template>
  <section
    id="lulusan"
    class="graduates-section"
    aria-labelledby="graduates-heading"
  >
    <LandingSectionHead
      id="graduates-heading"
      title="Pilihan setelah lulus"
      lead="Pilih yang paling cocok denganmu."
    />
    <div class="graduates-layout">
      <div class="graduates-interests">
        <Button
          v-for="school in NEXT_SCHOOLS"
          :key="school.id"
          :variant="school.id === activeId ? 'default' : 'outline'"
          class="landing-option"
          type="button"
          :aria-pressed="school.id === activeId"
          @click="activeId = school.id"
        >
          {{ school.interest }}
        </Button>
      </div>
      <div
        v-if="active"
        class="graduates-answer"
        role="status"
      >
        <p class="graduates-name arrow-room">{{ active.name }}</p>
        <p>{{ active.text }}</p>
        <p class="sample-note">
          <Badge variant="default">Contoh</Badge>
          Nama sekolah tujuan alumni akan ditulis di sini.
        </p>
      </div>
    </div>
    <ChoiceArrow
      :choice="activeId"
      from=".landing-option[aria-pressed='true']"
      to=".graduates-name"
    />
  </section>
</template>
