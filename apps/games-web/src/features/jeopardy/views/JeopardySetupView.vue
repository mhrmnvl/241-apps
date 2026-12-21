<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ArrowRight, BookOpen, LayoutGrid, Play, RotateCcw } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Label } from '@mts241alikhlash/ui/label'
import TeamSetupList from '@/features/mystery-box/components/TeamSetupList.vue'
import type { TimerPreset } from '@/features/mystery-box/domain/types'
import { useQuestionBank } from '@/features/question-bank/composables/useQuestionBank'
import JeopardyOptionsGrid from '../components/JeopardyOptionsGrid.vue'
import { createJeopardySession } from '../domain/engine'
import {
  clearJeopardySession,
  loadJeopardySession,
  saveJeopardySession,
} from '../domain/session-storage'
import type { JeopardySession } from '../domain/types'

const router = useRouter()
const bank = useQuestionBank()

const selectedPackIds = ref<string[]>([])
const teams = ref<string[]>(['Tim A', 'Tim B', 'Tim C'])
const rowsPerColumn = ref(4)
const timerSeconds = ref<TimerPreset>(30)
const enableDailyDouble = ref(true)
const shuffleQuestions = ref(true)
const savedSession = ref<JeopardySession | null>(null)

onMounted(async () => {
  savedSession.value = loadJeopardySession()
  try {
    await bank.loadPacks()
    if (selectedPackIds.value.length === 0) {
      selectedPackIds.value = bank.packs.value
        .filter((p) => p.questions.length > 0)
        .slice(0, 4)
        .map((p) => p.id)
    }
  } catch {
    toast.error('Gagal memuat Bank Soal dari penyimpanan browser.')
  }
})

const selectedPacks = computed(() =>
  selectedPackIds.value
    .map((id) => bank.packs.value.find((p) => p.id === id))
    .filter((p): p is NonNullable<typeof p> => Boolean(p)),
)

function togglePack(packId: string): void {
  if (selectedPackIds.value.includes(packId)) {
    selectedPackIds.value = selectedPackIds.value.filter((id) => id !== packId)
    return
  }
  if (selectedPackIds.value.length >= 5) {
    toast.info('Maksimal 5 paket kategori per papan.')
    return
  }
  selectedPackIds.value = [...selectedPackIds.value, packId]
}

async function startGame(): Promise<void> {
  const packs = selectedPacks.value.filter((p) => p.questions.length > 0)
  if (packs.length === 0) {
    toast.error('Pilih minimal 1 paket soal yang memiliki pertanyaan.')
    return
  }
  const cleanTeams = teams.value
    .map((name, idx) => name.trim() || `Kelompok ${idx + 1}`)
    .slice(0, 4)
  const title =
    packs.length === 1
      ? (packs[0]?.title ?? 'Papan Poin')
      : `${packs.length} Kategori Campuran`

  const session = createJeopardySession(packs, {
    packIds: packs.map((p) => p.id),
    title,
    teams: cleanTeams,
    rowsPerColumn: rowsPerColumn.value,
    enableDailyDouble: enableDailyDouble.value,
    shuffleQuestions: shuffleQuestions.value,
    timerSeconds: timerSeconds.value,
  })
  saveJeopardySession(session)
  await router.push('/main/papan-poin/papan')
}

async function resumeSavedSession(): Promise<void> {
  await router.push('/main/papan-poin/papan')
}

function discardSavedSession(): void {
  clearJeopardySession()
  savedSession.value = null
}
</script>

<template>
  <div class="space-y-6">
    <section class="flex flex-wrap items-end justify-between gap-4">
      <div class="space-y-1">
        <h1 class="text-2xl font-bold tracking-tight">
          Pengaturan Papan Poin (Jeopardy)
        </h1>
        <p class="text-sm text-muted-foreground">
          Pilih 1 paket (otomatis terbagi jadi beberapa kolom) atau gabungkan
          2–5 paket berbeda sebagai kolom kategori bertingkat 100–500 poin.
        </p>
      </div>
      <Button
        as-child
        variant="outline"
        size="sm"
      >
        <router-link to="/bank-soal">
          <BookOpen class="size-4" />
          Kelola Bank Soal
        </router-link>
      </Button>
    </section>

    <Alert v-if="savedSession">
      <AlertDescription>
        <div class="flex flex-wrap items-center justify-between gap-3">
          <span>
            Ada sesi Papan Poin yang belum selesai ({{
              savedSession.config.title
            }}).
          </span>
          <div class="flex gap-2">
            <Button
              type="button"
              size="sm"
              @click="resumeSavedSession"
            >
              <ArrowRight class="size-4" />
              Lanjutkan Sesi
            </Button>
            <Button
              type="button"
              size="sm"
              variant="ghost"
              @click="discardSavedSession"
            >
              <RotateCcw class="size-4" />
              Hapus
            </Button>
          </div>
        </div>
      </AlertDescription>
    </Alert>

    <Card>
      <CardHeader>
        <CardTitle class="flex items-center gap-2">
          <LayoutGrid class="size-5" />
          Konfigurasi Papan Poin
        </CardTitle>
        <CardDescription>
          {{ selectedPacks.length }} paket dipilih · tingkat 100–{{
            rowsPerColumn * 100
          }}
          poin.
        </CardDescription>
      </CardHeader>
      <CardContent>
        <div class="space-y-6">
          <div class="space-y-2">
            <Label>Pilih 1–5 Paket Kategori</Label>
            <div class="grid gap-3 md:grid-cols-2">
              <button
                v-for="pack in bank.packs.value"
                :key="pack.id"
                type="button"
                class="flex flex-col items-start gap-1 rounded-xl border p-3 text-left transition"
                :class="
                  selectedPackIds.includes(pack.id)
                    ? 'border-primary bg-primary/5 ring-1 ring-primary'
                    : 'border-border hover:bg-muted/50'
                "
                @click="togglePack(pack.id)"
              >
                <div class="flex w-full items-center justify-between gap-2">
                  <span class="font-medium">{{ pack.title }}</span>
                  <Badge variant="secondary">
                    {{ pack.questions.length }} soal
                  </Badge>
                </div>
                <span class="text-xs text-muted-foreground">
                  {{ pack.subject }}
                </span>
              </button>
            </div>
          </div>

          <TeamSetupList v-model:teams="teams" />

          <JeopardyOptionsGrid
            v-model:rows-per-column="rowsPerColumn"
            v-model:timer-seconds="timerSeconds"
            v-model:enable-daily-double="enableDailyDouble"
            v-model:shuffle-questions="shuffleQuestions"
          />
        </div>
      </CardContent>
      <CardFooter>
        <Button
          type="button"
          class="w-full"
          size="lg"
          data-testid="start-jeopardy-btn"
          :disabled="selectedPacks.length === 0"
          @click="startGame"
        >
          <Play class="size-4" />
          Mulai Papan Poin di Proyektor
        </Button>
      </CardFooter>
    </Card>
  </div>
</template>
