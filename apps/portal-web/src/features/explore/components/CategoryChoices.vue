<script setup lang="ts">
import { RouterLink } from 'vue-router'
import { sectionHref } from '@/features/landing/data/landingSections'
import { EXPLORE_CATEGORIES } from '../data/categories'
import { CATEGORY_DRAWINGS } from '../data/categoryDrawings'
</script>

<template>
  <section
    id="kategori"
    class="explore-categories"
    aria-labelledby="categories-heading"
  >
    <h2
      id="categories-heading"
      class="landing-heading"
    >
      Mau buka yang mana?
    </h2>
    <ul class="category-list">
      <li
        v-for="{ id, label, text } in EXPLORE_CATEGORIES"
        :key="id"
      >
        <RouterLink
          :to="sectionHref(id)"
          class="category-card marker-panel marker-panel--white marker-frame"
        >
          <img
            :src="CATEGORY_DRAWINGS[id]"
            alt=""
            width="64"
            height="64"
          />
          <span class="category-name">{{ label }}</span>
          <span>{{ text }}</span>
        </RouterLink>
      </li>
    </ul>
  </section>
</template>
