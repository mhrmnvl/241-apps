<script setup lang="ts">
import { PageCard } from '@mts241alikhlash/ui'
import { computed, onMounted, ref } from 'vue'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import LauncherAppGrid from '../components/LauncherAppGrid.vue'
import LauncherHeroPanel from '../components/LauncherHeroPanel.vue'
import { useLauncherApps } from '../composables/useLauncherApps'
import { useLauncherClock } from '../composables/useLauncherClock'
import { agendaService } from '../services/agendaService'
import type { UpcomingAgenda } from '../types'

const store = useAuthStore()
const { greeting, today, time, hijri } = useLauncherClock()
const { apps, loaded, query, category, categories, tiles, denied, loadApps } =
  useLauncherApps()

const fullName = computed(
  () => store.user?.name?.trim() || store.user?.username || 'Pengguna',
)

const initials = computed(() =>
  fullName.value
    .split(/\s+/)
    .slice(0, 2)
    .map((word) => word[0]?.toUpperCase() ?? '')
    .join(''),
)

const firstName = computed(
  () => store.user?.name?.trim().split(/\s+/)[0] || null,
)

const username = computed(() => store.user?.username ?? '')
const agenda = ref<UpcomingAgenda[] | null>([])
const agendaLoaded = ref(false)

onMounted(async () => {
  void agendaService.upcoming(3).then((items) => {
    agenda.value = items
    agendaLoaded.value = true
  })
  await loadApps()
})
</script>

<template>
  <PageCard title="Peluncur Aplikasi">
    <Alert
      v-if="denied"
      variant="destructive"
      role="alert"
    >
      <AlertDescription>
        Akun Anda belum punya akses ke {{ denied }}. Minta admin menambahkan
        peran yang sesuai.
      </AlertDescription>
    </Alert>

    <div class="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
      <LauncherHeroPanel
        v-model:query="query"
        :today="today"
        :hijri="hijri"
        :time="time"
        :greeting="greeting"
        :first-name="firstName"
        :full-name="fullName"
        :initials="initials"
        :username="username"
        :app-count="apps.length"
        :agenda="agenda"
        :agenda-loaded="agendaLoaded"
      />

      <LauncherAppGrid
        v-model:category="category"
        :categories="categories"
        :tiles="tiles"
        :app-count="apps.length"
        :loaded="loaded"
        :query="query"
      />
    </div>
  </PageCard>
</template>
