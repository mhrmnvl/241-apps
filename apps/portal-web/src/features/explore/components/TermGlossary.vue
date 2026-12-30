<script setup lang="ts">
import SearchField from '@/shared/components/SearchField.vue'
import { computed, ref } from 'vue'
import { GLOSSARY } from '../data/glossary'

const emit = defineEmits<{ done: [] }>()

const query = ref('')
const matches = computed(() => {
  const needle = query.value.trim().toLowerCase()
  return GLOSSARY.filter(({ term, meaning }) =>
    `${term} ${meaning}`.toLowerCase().includes(needle),
  )
})
</script>

<template>
  <div
    class="glossary"
    role="group"
    aria-labelledby="glossary-title"
  >
    <h3
      id="glossary-title"
      class="tool-title"
    >
      Kamus istilah madrasah
    </h3>
    <div class="mt-4 w-full sm:w-96">
      <SearchField
        v-model="query"
        label="Cari istilah"
        placeholder="Misalnya murajaah"
        autocomplete="off"
        @change="emit('done')"
      />
    </div>
    <p
      class="tool-note"
      role="status"
    >
      {{
        matches.length > 0
          ? `${matches.length} istilah`
          : 'Belum ada di kamus. Tanyakan lewat halaman beranda.'
      }}
    </p>
    <dl class="glossary-list">
      <div
        v-for="item in matches"
        :key="item.term"
      >
        <dt>{{ item.term }}</dt>
        <dd>{{ item.meaning }}</dd>
      </div>
    </dl>
  </div>
</template>
