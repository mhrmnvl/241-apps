<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import {
  PERSON_GROUPS,
  SAMPLE_LEADERS,
  SAMPLE_STAFF,
  type Person,
  type PersonGroup,
} from '../data/samplePeople'
import type { SchoolLeadershipMember } from '../types'
import { revealTab } from '../utils/revealTab'
import LandingSectionHead from './LandingSectionHead.vue'

const props = defineProps<{ leadership: SchoolLeadershipMember[] }>()

const activeGroup = ref<PersonGroup | null>(null)
const openId = ref<string | null>('sample-principal')

const people = computed<Person[]>(() => {
  const leaders = props.leadership.map((leader): Person => ({
    id: `${leader.userId}-${leader.positionName}`,
    name: leader.name ?? 'Pimpinan madrasah',
    role: leader.positionName,
    group: 'Pimpinan',
    portrait: null,
    message: 'Pesan singkat untuk siswa akan ditulis di sini.',
  }))
  return [...(leaders.length ? leaders : SAMPLE_LEADERS), ...SAMPLE_STAFF]
})

const visiblePeople = computed(() =>
  people.value.filter(
    (person) => !activeGroup.value || person.group === activeGroup.value,
  ),
)

function initials(name: string): string {
  return name
    .split(/\s+/)
    .slice(0, 2)
    .map((word) => word.charAt(0).toUpperCase())
    .join('')
}
</script>

<template>
  <section
    id="guru"
    class="people-section"
    aria-labelledby="people-heading"
  >
    <LandingSectionHead
      id="people-heading"
      title="Orang-orang yang mendampingi siswa"
      lead="Ketuk potretnya untuk membaca pesan mereka."
      is-sample
    />
    <div
      class="marker-tabs"
      role="group"
      aria-label="Kelompok"
      @click="revealTab"
      @focusin="revealTab"
    >
      <Button
        v-for="group in [null, ...PERSON_GROUPS]"
        :key="group ?? 'all'"
        class="marker-tab"
        variant="ghost"
        type="button"
        :aria-pressed="activeGroup === group"
        @click="activeGroup = group"
      >
        {{ group ?? 'Semua' }}
      </Button>
    </div>
    <ul class="people-grid">
      <li
        v-for="person in visiblePeople"
        :key="person.id"
        :class="{ 'person-expanded': openId === person.id }"
      >
        <button
          type="button"
          class="person"
          :aria-expanded="openId === person.id"
          @click="openId = openId === person.id ? null : person.id"
        >
          <span class="person-arch">
            <span
              v-if="openId === person.id"
              class="person-message"
            >
              {{ person.message }}
            </span>
            <span
              v-else
              class="person-initials"
              aria-hidden="true"
            >
              {{ initials(person.name) }}
            </span>
          </span>
          <span class="person-name">{{ person.name }}</span>
          <span class="person-role">{{ person.role }}</span>
        </button>
      </li>
    </ul>
  </section>
</template>
