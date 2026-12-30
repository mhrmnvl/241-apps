<script setup lang="ts">
import { computed, ref } from 'vue'
import { SAMPLE_BOOKS } from '../data/sampleServices'
import LandingSectionHead from './LandingSectionHead.vue'

const openId = ref('novel')
const open = computed(() => SAMPLE_BOOKS.find(({ id }) => id === openId.value))
</script>

<template>
  <section
    id="perpustakaan"
    class="library-section"
    aria-labelledby="library-heading"
  >
    <LandingSectionHead
      id="library-heading"
      title="Tarik satu buku dari rak"
      is-sample
    />
    <div class="library-layout">
      <div class="book-shelf">
        <button
          v-for="book in SAMPLE_BOOKS"
          :key="book.id"
          type="button"
          class="book"
          :style="{ height: `${book.height}%` }"
          :aria-pressed="book.id === openId"
          @click="openId = book.id"
        >
          <span>{{ book.spine }}</span>
        </button>
      </div>
      <div
        v-if="open"
        class="library-open"
        role="status"
      >
        <h3 class="campus-name">{{ open.spine }}</h3>
        <p>{{ open.text }}</p>
        <p class="library-catalog">
          Judul, penulis, dan jumlah buku akan ditulis di sini.
        </p>
      </div>
    </div>
  </section>
</template>
