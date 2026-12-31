<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Check } from '@lucide/vue'
import { computed, ref } from 'vue'
import { RouterLink } from 'vue-router'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import { sectionHref } from '../data/landingSections'
import type { SchoolProfileStructure } from '../types'
import { structureLines } from '../utils/structureLines'
import LandingSectionHead from './LandingSectionHead.vue'

const props = defineProps<{ structure: SchoolProfileStructure | undefined }>()

const chosenNeed = ref(0)
const chosenRole = ref('')
const roles = computed(() => props.structure?.roles ?? [])
const needs = computed(() => props.structure?.needs ?? [])
const levels = computed(() =>
  [1, 2, 3]
    .map((level) => roles.value.filter((role) => role.level === level))
    .filter((row) => row.length > 0)
    .map((row, place, rows) => ({
      row,
      style: {
        '--columns': row.length,
        '--lines': structureLines(rows[place - 1]?.length ?? 1, row.length),
      },
    })),
)
const activeNeed = computed(() =>
  chosenRole.value ? undefined : needs.value[chosenNeed.value],
)
const active = computed(() => {
  const id = activeNeed.value?.roleId ?? chosenRole.value
  return roles.value.find((role) => role.id === id) ?? levels.value[0]?.row[0]
})

function chooseNeed(place: number) {
  chosenNeed.value = place
  chosenRole.value = ''
}
</script>

<template>
  <section
    v-if="active"
    id="struktur"
    class="structure-section"
    aria-labelledby="structure-heading"
  >
    <div class="structure-introduction">
      <LandingSectionHead
        id="structure-heading"
        title="Harus bicara dengan siapa?"
        :lead="
          needs.length > 0
            ? 'Pilih urusan Anda, lalu orangnya menyala di bagan.'
            : 'Pilih jabatannya, lalu tugasnya tampil di sini.'
        "
      />
      <div
        v-if="needs.length > 0"
        class="explorer-tabs sliding-row"
      >
        <Button
          v-for="(need, place) in needs"
          :key="place"
          class="marker-chip"
          variant="outline"
          type="button"
          :aria-pressed="need === activeNeed"
          @click="chooseNeed(place)"
        >
          <Check
            v-if="need === activeNeed"
            aria-hidden="true"
          />
          {{ need.label }}
        </Button>
        <RowHints />
      </div>
    </div>
    <div class="structure-layout">
      <ol class="structure-levels marker-frame">
        <li
          v-for="{ row, style } in levels"
          :key="row[0]?.id"
          class="structure-level"
          :class="{
            'structure-level--one': row.length === 1,
            'structure-level--four': row.length === 4,
          }"
          :style="style"
        >
          <Button
            v-for="role in row"
            :key="role.id"
            type="button"
            class="structure-role"
            variant="outline"
            :aria-pressed="role.id === active.id"
            @click="chosenRole = role.id"
          >
            {{ role.name }}
          </Button>
        </li>
      </ol>
      <div
        class="structure-detail"
        role="status"
      >
        <h3 class="campus-name arrow-room">{{ active.name }}</h3>
        <p>{{ active.duty }}</p>
        <Button
          as-child
          variant="link"
        >
          <RouterLink :to="sectionHref('tanya-jawab')"
            >Kirim pertanyaan</RouterLink
          >
        </Button>
      </div>
    </div>
    <ChoiceArrow
      :choice="`${activeNeed ? chosenNeed : ''} ${active.id}`"
      :from="
        activeNeed
          ? '.marker-chip[aria-pressed=true]'
          : '.structure-role[aria-pressed=true]'
      "
      :to="
        activeNeed
          ? '.structure-role[aria-pressed=true]'
          : '.structure-detail .campus-name'
      "
    />
  </section>
</template>
