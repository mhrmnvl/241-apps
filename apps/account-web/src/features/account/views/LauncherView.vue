<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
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
  () => store.user?.name?.trim() || store.user?.identifier || 'Pengguna',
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

const identifier = computed(() => store.user?.identifier ?? '')
const agenda = ref<UpcomingAgenda[]>([])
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Peluncur Aplikasi</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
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

        <div class="grid flex-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
          <LauncherHeroPanel
            v-model:query="query"
            :today="today"
            :hijri="hijri"
            :time="time"
            :greeting="greeting"
            :first-name="firstName"
            :full-name="fullName"
            :initials="initials"
            :identifier="identifier"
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
      </CardContent>

      <CardFooter plain />
    </Card>
  </div>
</template>
