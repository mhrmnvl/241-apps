<script setup lang="ts">
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import { useLibraryTitlesQuery } from '../composables/useLanding'
import LandingSectionHead from './LandingSectionHead.vue'

const HEIGHTS = [88, 72, 94, 100, 78, 64, 90, 98]

const { data, isPending } = useLibraryTitlesQuery()
const books = computed(() => data.value ?? [])
const openPlace = ref(0)
const open = computed(() => books.value[openPlace.value] ?? books.value[0])
</script>

<template>
  <section
    v-if="isPending || books.length"
    id="perpustakaan"
    class="library-section"
    aria-labelledby="library-heading"
  >
    <LandingSectionHead
      id="library-heading"
      title="Koleksi perpustakaan"
    />
    <p
      v-if="!open"
      role="status"
    >
      Memuat koleksi...
    </p>
    <template v-else>
      <div class="library-layout">
        <div class="book-shelf sliding-row">
          <button
            v-for="(book, place) in books"
            :key="place"
            type="button"
            class="book"
            :style="{ height: `${HEIGHTS[place % HEIGHTS.length]}%` }"
            :aria-pressed="book === open"
            @click="openPlace = place"
          >
            <span>{{ book.title }}</span>
          </button>
          <RowHints />
        </div>
        <div
          class="library-open"
          role="status"
        >
          <div>
            <h3 class="campus-name">{{ open.title }}</h3>
            <p>{{ open.author }}</p>
          </div>
          <div>
            <p>{{ open.category }}</p>
            <p>
              <strong>{{
                open.available ? 'Bisa dipinjam' : 'Sedang dipinjam'
              }}</strong>
            </p>
          </div>
        </div>
      </div>
      <ChoiceArrow
        :choice="openPlace"
        from=".book[aria-pressed='true']"
        to=".library-open"
      />
    </template>
  </section>
</template>
