<script setup lang="ts">
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { landingApi } from '../api/landingApi'
import { useServedSections } from '../composables/useServedSections'
import type { PublicSchoolProfile, PublicSearchResult } from '../types'
import { searchLocalProfile } from '../utils/localProfileSearch'
import SearchField from '@/shared/components/SearchField.vue'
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
const remoteLoading = ref(false)
const remoteError = ref(false)
const remoteResult = ref<PublicSearchResult>({ ...EMPTY_REMOTE })

let debounceTimer: ReturnType<typeof setTimeout> | null = null
let requestToken = 0

const { filledParts } = useServedSections(() => props.open)
const trimmedQuery = computed(() => query.value.trim())
const localHits = computed(() =>
  searchLocalProfile(props.profile, trimmedQuery.value, filledParts.value),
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

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) return
    if (debounceTimer) {
      clearTimeout(debounceTimer)
      debounceTimer = null
    }
    query.value = ''
    remoteLoading.value = false
    remoteError.value = false
    remoteResult.value = { ...EMPTY_REMOTE }
  },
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
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="closeModal"
  >
    <DialogContent
      size="xl"
      :aria-describedby="undefined"
    >
      <DialogHeader standard>
        <DialogTitle>Cari di MTs Persis 241 Al-Ikhlash</DialogTitle>
      </DialogHeader>

      <div class="search-field-wrap">
        <SearchField
          v-model="query"
          label="Cari mapel, kegiatan, berita, atau halaman"
          placeholder="Misalnya fikih"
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
    </DialogContent>
  </Dialog>
</template>
