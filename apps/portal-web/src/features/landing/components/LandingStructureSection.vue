<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Check } from '@lucide/vue'
import { computed, ref } from 'vue'
import { SAMPLE_NEEDS, SAMPLE_ROLES } from '../data/sampleStructure'
import LandingSectionHead from './LandingSectionHead.vue'

const LEVELS = [1, 2, 3].map((level) =>
  SAMPLE_ROLES.filter((role) => role.level === level),
)
const activeId = ref('homeroom')
const active = computed(() =>
  SAMPLE_ROLES.find(({ id }) => id === activeId.value),
)
const activeNeed = ref(SAMPLE_NEEDS[1]?.label ?? '')

function chooseNeed(label: string, roleId: string) {
  activeNeed.value = label
  activeId.value = roleId
}

function chooseRole(id: string) {
  activeNeed.value = ''
  activeId.value = id
}
</script>

<template>
  <section
    id="struktur"
    class="structure-section"
    aria-labelledby="structure-heading"
  >
    <div class="structure-introduction">
      <LandingSectionHead
        id="structure-heading"
        title="Harus bicara dengan siapa?"
        lead="Pilih urusanmu, nanti orangnya menyala di bagan."
        is-sample
      />
      <div class="explorer-tabs">
        <Button
          v-for="need in SAMPLE_NEEDS"
          :key="need.label"
          class="marker-chip"
          variant="outline"
          type="button"
          :aria-pressed="need.label === activeNeed"
          @click="chooseNeed(need.label, need.roleId)"
        >
          <Check
            v-if="need.label === activeNeed"
            aria-hidden="true"
          />
          {{ need.label }}
        </Button>
        <span
          v-if="activeNeed === SAMPLE_NEEDS[1]?.label"
          class="structure-arrow"
          aria-hidden="true"
        />
      </div>
    </div>
    <div class="structure-layout">
      <ol class="structure-levels">
        <li
          v-for="(roles, level) in LEVELS"
          :key="level"
          class="structure-level"
        >
          <Button
            v-for="role in roles"
            :key="role.id"
            type="button"
            class="structure-role"
            variant="outline"
            :aria-pressed="role.id === activeId"
            @click="chooseRole(role.id)"
          >
            {{ role.name }}
          </Button>
        </li>
      </ol>
      <div
        v-if="active"
        class="structure-detail"
        role="status"
      >
        <h3 class="campus-name">{{ active.name }}</h3>
        <p>{{ active.duty }}</p>
        <Button
          as="a"
          variant="link"
          href="/#tanya-jawab"
        >
          Kirim pertanyaan
        </Button>
      </div>
    </div>
  </section>
</template>
