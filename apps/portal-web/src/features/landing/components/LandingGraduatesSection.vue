<script setup lang="ts">
import type { components } from '@mts241alikhlash/portal-api'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import LandingSectionHead from './LandingSectionHead.vue'

const props = withDefaults(
  defineProps<{
    graduates?: components['schemas']['SchoolProfileGraduateDto'][]
  }>(),
  { graduates: () => [] },
)
const picked = ref(0)
const activeIndex = computed(() =>
  props.graduates[picked.value] ? picked.value : 0,
)
const active = computed(() => props.graduates[activeIndex.value])
const canChoose = computed(() => props.graduates.length > 1)
</script>

<template>
  <section
    v-if="active"
    id="lulusan"
    class="graduates-section"
    aria-labelledby="graduates-heading"
  >
    <LandingSectionHead
      id="graduates-heading"
      title="Pilihan setelah lulus"
      :lead="canChoose ? 'Pilih yang paling cocok denganmu.' : undefined"
    />
    <div :class="{ 'graduates-layout': canChoose }">
      <div
        v-if="canChoose"
        class="graduates-interests"
      >
        <Button
          v-for="(school, index) in graduates"
          :key="index"
          :variant="index === activeIndex ? 'default' : 'outline'"
          class="landing-option"
          type="button"
          :aria-pressed="index === activeIndex"
          @click="picked = index"
        >
          {{ school.interest }}
        </Button>
      </div>
      <div
        class="graduates-answer"
        :role="canChoose ? 'status' : undefined"
      >
        <p
          class="graduates-name"
          :class="{ 'arrow-room': canChoose }"
        >
          {{ active.name }}
        </p>
        <p v-if="!canChoose">{{ active.interest }}</p>
        <p>{{ active.text }}</p>
        <div v-if="active.schools?.length">
          <h3>Sekolah tujuan alumni</h3>
          <ul>
            <li
              v-for="(school, index) in active.schools"
              :key="index"
            >
              {{ school }}
            </li>
          </ul>
        </div>
      </div>
    </div>
    <ChoiceArrow
      v-if="canChoose"
      :choice="activeIndex"
      from=".landing-option[aria-pressed='true']"
      to=".graduates-name"
    />
  </section>
</template>
