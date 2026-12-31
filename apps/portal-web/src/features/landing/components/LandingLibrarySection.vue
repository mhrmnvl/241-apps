<script setup lang="ts">
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import PartUnavailable from '@/shared/components/PartUnavailable.vue'
import { useLibraryTitlesQuery } from '../composables/useLanding'
import LandingSectionHead from './LandingSectionHead.vue'

const HEIGHTS = [88, 72, 94, 100, 78, 64, 90, 98]

const { data, isLoadingError, refetch } = useLibraryTitlesQuery()
const books = computed(() => data.value ?? [])
const openPlace = ref(0)
const open = computed(() => books.value[openPlace.value] ?? books.value[0])
</script>

<template>
  <section
    v-if="books.length || isLoadingError"
    :id="books.length ? 'perpustakaan' : undefined"
    class="library-section"
    aria-labelledby="library-heading"
  >
    <LandingSectionHead
      id="library-heading"
      title="Koleksi perpustakaan"
    />
    <PartUnavailable
      v-if="isLoadingError"
      :retry="() => refetch()"
    />
    <template v-else-if="open">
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
