<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ArrowRight, BookOpen, Play, RotateCcw } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useQuestionBank } from '@/features/question-bank/composables/useQuestionBank'
import PackSelectorGrid from '../components/PackSelectorGrid.vue'
import SetupOptionsGrid from '../components/SetupOptionsGrid.vue'
import TeamSetupList from '../components/TeamSetupList.vue'
import { computeSurpriseCount } from '../domain/board-generator'
import { createMysteryBoxSession } from '../domain/engine'
import {
  clearMysteryBoxSession,
  loadMysteryBoxSession,
  saveMysteryBoxSession,
} from '../domain/session-storage'
import type { MysteryBoxSession, TimerPreset } from '../domain/types'

const route = useRoute()
const router = useRouter()
const bank = useQuestionBank()

const selectedPackId = ref('')
const teams = ref<string[]>(['Tim A', 'Tim B'])
const questionLimit = ref<number | null>(null)
const shuffleBoxes = ref(true)
const enableSurprises = ref(true)
const basePointsText = ref('100')
const timerSeconds = ref<TimerPreset>(0)
const savedSession = ref<MysteryBoxSession | null>(null)

const selectedPack = computed(
  () => bank.packs.value.find((p) => p.id === selectedPackId.value) ?? null,
)

const activeQuestionCount = computed(() => {
  const total = selectedPack.value?.questions.length ?? 0
  if (questionLimit.value === null) return total
  return Math.min(total, questionLimit.value)
})

const totalBoxCount = computed(() => {
  const qCount = activeQuestionCount.value
  if (qCount === 0) return 0
  return enableSurprises.value ? qCount + computeSurpriseCount(qCount) : qCount
})

onMounted(async () => {
  const existing = loadMysteryBoxSession()
  savedSession.value = existing?.phase === 'PLAYING' ? existing : null
  try {
    const loaded = await bank.loadPacks()
    const fromQuery = String(route.query.packId ?? '')
    if (fromQuery && loaded.some((p) => p.id === fromQuery)) {
      selectedPackId.value = fromQuery
      return
    }
    const firstUsable = loaded.find((p) => p.questions.length > 0) ?? loaded[0]
    if (firstUsable) selectedPackId.value = firstUsable.id
  } catch {
    toast.error('Gagal memuat daftar Bank Soal dari browser.')
  }
})

async function resumeSavedSession(): Promise<void> {
  await router.push('/main/kotak-bernomor/papan')
}

function discardSavedSession(): void {
  clearMysteryBoxSession()
  savedSession.value = null
}

async function startGame(): Promise<void> {
  const pack = selectedPack.value
  if (!pack || pack.questions.length === 0) {
    toast.error('Pilih paket yang memiliki minimal 1 soal.')
    return
  }
  const parsedPoints = Number.parseInt(basePointsText.value, 10)
  const basePoints =
    Number.isFinite(parsedPoints) && parsedPoints > 0 ? parsedPoints : 100
  const session = createMysteryBoxSession(pack, {
    packId: pack.id,
    packTitle: pack.title,
    teams: teams.value.map((name, idx) => name.trim() || `Tim ${idx + 1}`),
    questionLimit: questionLimit.value,
    shuffleBoxes: shuffleBoxes.value,
    enableSurprises: enableSurprises.value,
    basePoints,
    timerSeconds: timerSeconds.value,
  })
  saveMysteryBoxSession(session)
  await router.push('/main/kotak-bernomor/papan')
}
</script>

<template>
  <div class="mx-auto max-w-3xl space-y-6">
    <section class="flex flex-wrap items-end justify-between gap-4">
      <div class="space-y-1">
        <h1 class="text-2xl font-bold tracking-tight">
          Pengaturan Kotak Bernomor
        </h1>
        <p class="text-sm text-muted-foreground">
          Siapkan paket soal, kelompok, dan aturan sebelum membuka papan
          proyektor.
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
            Ada sesi sebelumnya yang belum selesai ({{
              savedSession.config.packTitle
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
        <CardTitle>Konfigurasi Permainan</CardTitle>
        <CardDescription>
          Papan akan berisi {{ totalBoxCount }} kotak ({{
            activeQuestionCount
          }}
          soal{{
            enableSurprises && activeQuestionCount > 0
              ? ` + ${computeSurpriseCount(activeQuestionCount)} kartu kejutan`
              : ''
          }}).
        </CardDescription>
      </CardHeader>
      <CardContent>
        <div class="space-y-6">
          <PackSelectorGrid
            v-model:selected-id="selectedPackId"
            :packs="bank.packs.value"
          />

          <TeamSetupList v-model:teams="teams" />

          <SetupOptionsGrid
            v-model:question-limit="questionLimit"
            v-model:base-points-text="basePointsText"
            v-model:timer-seconds="timerSeconds"
            v-model:enable-surprises="enableSurprises"
            v-model:shuffle-boxes="shuffleBoxes"
          />
        </div>
      </CardContent>
      <CardFooter>
        <Button
          type="button"
          class="w-full"
          size="lg"
          data-testid="start-game-btn"
          :disabled="!selectedPack || selectedPack.questions.length === 0"
          @click="startGame"
        >
          <Play class="size-4" />
          Mulai Main di Papan Proyektor
        </Button>
      </CardFooter>
    </Card>
  </div>
</template>
