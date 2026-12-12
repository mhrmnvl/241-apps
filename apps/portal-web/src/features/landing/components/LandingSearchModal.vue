<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { landingApi } from '../api/landingApi'
import type { PublicSchoolProfile, PublicSearchResult } from '../types'
import { trapFocus } from '../utils/focusTrap'
import { searchLocalProfile } from '../utils/localProfileSearch'
import LandingSearchResults from './LandingSearchResults.vue'

const props = defineProps<{
  open: boolean
  profile: PublicSchoolProfile | null
}>()

const emit = defineEmits<{
  close: []
}>()

const EMPTY_REMOTE: PublicSearchResult = {
  posts: [],
  pages: [],
  agendas: [],
  albums: [],
}

const query = ref('')
const dialogRef = ref<HTMLElement | null>(null)
const inputRef = ref<HTMLInputElement | null>(null)
const remoteLoading = ref(false)
const remoteError = ref(false)
const remoteResult = ref<PublicSearchResult>({ ...EMPTY_REMOTE })

let debounceTimer: ReturnType<typeof setTimeout> | null = null
let requestToken = 0
let lastFocusedElement: HTMLElement | null = null

const trimmedQuery = computed(() => query.value.trim())
const localHits = computed(() =>
  searchLocalProfile(props.profile, trimmedQuery.value),
)

async function runRemoteSearch(q: string) {
  const token = ++requestToken
  remoteLoading.value = true
  remoteError.value = false
  try {
    const data = await landingApi.search(q)
    if (token !== requestToken) return
    remoteResult.value = data
  } catch {
    if (token !== requestToken) return
    remoteError.value = true
    remoteResult.value = { ...EMPTY_REMOTE }
  } finally {
    if (token === requestToken) {
      remoteLoading.value = false
    }
  }
}

function handleRetry() {
  if (trimmedQuery.value.length >= 2) {
    void runRemoteSearch(trimmedQuery.value)
  }
}

function closeModal() {
  emit('close')
}

function handleWindowKeydown(event: KeyboardEvent) {
  if (!props.open) return
  if (event.key === 'Escape') {
    event.preventDefault()
    closeModal()
    return
  }
  if (event.key === 'Tab') {
    trapFocus(dialogRef.value, event)
  }
}

watch(
  () => props.open,
  async (isOpen) => {
    if (isOpen) {
      lastFocusedElement =
        document.activeElement instanceof HTMLElement
          ? document.activeElement
          : null
      if (typeof window !== 'undefined') {
        window.addEventListener('keydown', handleWindowKeydown)
      }
      await nextTick()
      inputRef.value?.focus()
    } else {
      if (typeof window !== 'undefined') {
        window.removeEventListener('keydown', handleWindowKeydown)
      }
      if (debounceTimer) {
        clearTimeout(debounceTimer)
        debounceTimer = null
      }
      query.value = ''
      remoteLoading.value = false
      remoteError.value = false
      remoteResult.value = { ...EMPTY_REMOTE }
      await nextTick()
      lastFocusedElement?.focus()
      lastFocusedElement = null
    }
  },
  { immediate: true },
)

watch(trimmedQuery, (next) => {
  if (debounceTimer) {
    clearTimeout(debounceTimer)
    debounceTimer = null
  }
  remoteError.value = false
  if (next.length < 2) {
    requestToken += 1
    remoteLoading.value = false
    remoteResult.value = { ...EMPTY_REMOTE }
    return
  }
  debounceTimer = setTimeout(() => {
    void runRemoteSearch(next)
  }, 250)
})

onBeforeUnmount(() => {
  if (debounceTimer) clearTimeout(debounceTimer)
  if (typeof window !== 'undefined') {
    window.removeEventListener('keydown', handleWindowKeydown)
  }
})
</script>

<template>
  <div
    v-if="open"
    ref="dialogRef"
    class="search-backdrop"
    role="dialog"
    aria-modal="true"
    aria-labelledby="landing-search-title"
    @click.self="closeModal"
    @keydown.escape.prevent="closeModal"
  >
    <div class="search-panel">
      <div class="search-panel-head">
        <h2
          id="landing-search-title"
          class="search-panel-title"
        >
          Cari di MTs Persis 241 Al-Ikhlash
        </h2>
        <button
          type="button"
          class="search-close-btn"
          aria-label="Tutup pencarian"
          @click="closeModal"
        >
          Tutup
        </button>
      </div>

      <div class="search-field-wrap">
        <label
          for="landing-search-input"
          class="search-label"
        >
          Ketik kata kunci mata pelajaran, kegiatan, berita, atau halaman
        </label>
        <input
          id="landing-search-input"
          ref="inputRef"
          v-model="query"
          type="search"
          class="search-input"
          placeholder="Contoh: Tahfidz, Matematika, PPDB, atau Agenda..."
          autocomplete="off"
        />
      </div>

      <LandingSearchResults
        :trimmed-query="trimmedQuery"
        :local-hits="localHits"
        :remote-result="remoteResult"
        :remote-loading="remoteLoading"
        :remote-error="remoteError"
        @close="closeModal"
        @retry="handleRetry"
      />
    </div>
  </div>
</template>
