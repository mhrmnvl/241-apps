<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { ref } from 'vue'
import { RouterLink } from 'vue-router'
import { VISITOR_GUIDES } from '../data/visitorGuides'

const activeId = ref(VISITOR_GUIDES[0]?.id)
</script>

<template>
  <section
    class="visitor-guide"
    aria-labelledby="visitor-heading"
  >
    <div>
      <h2
        id="visitor-heading"
        class="landing-heading"
      >
        Kamu datang sebagai siapa?
      </h2>
      <div class="visitor-tabs">
        <Button
          v-for="guide in VISITOR_GUIDES"
          :key="guide.id"
          variant="ghost"
          type="button"
          :aria-pressed="guide.id === activeId"
          @click="activeId = guide.id"
        >
          {{ guide.label }}
        </Button>
      </div>
    </div>
    <div class="visitor-groups">
      <article
        v-for="guide in VISITOR_GUIDES"
        :key="guide.id"
        class="visitor-group marker-panel marker-panel--navy"
        :class="{ 'visitor-group--selected': guide.id === activeId }"
      >
        <h3>{{ guide.label }}</h3>
        <ul class="visitor-links">
          <li
            v-for="link in guide.links"
            :key="link.to"
          >
            <RouterLink
              :to="link.to"
              class="visitor-link"
            >
              {{ link.label }}
            </RouterLink>
          </li>
        </ul>
      </article>
    </div>
  </section>
</template>
