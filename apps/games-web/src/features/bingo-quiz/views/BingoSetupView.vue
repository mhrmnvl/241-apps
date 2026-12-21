<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ArrowRight, BookOpen, Grid2x2, Play, RotateCcw } from '@lucide/vue'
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
import PackSelectorGrid from '@/features/mystery-box/components/PackSelectorGrid.vue'
import TeamSetupList from '@/features/mystery-box/components/TeamSetupList.vue'
import type { TimerPreset } from '@/features/mystery-box/domain/types'
import { useQuestionBank } from '@/features/question-bank/composables/useQuestionBank'
import BingoOptionsGrid from '../components/BingoOptionsGrid.vue'
import { createBingoSession } from '../domain/engine'
import {
  clearBingoSession,
  loadBingoSession,
  saveBingoSession,
} from '../domain/session-storage'
import type { BingoGridSize, BingoSession, BingoWinMode } from '../domain/types'

const router = useRouter()
const bank = useQuestionBank()

const selectedPackId = ref('')
const teams = ref<string[]>(['Tim Biru', 'Tim Hijau'])
const gridSize = ref<BingoGridSize>(3)
const winMode = ref<BingoWinMode>('FIRST_LINE')
const timerSeconds = ref<TimerPreset>(30)
const shuffleQuestions = ref(true)
const savedSession = ref<BingoSession | null>(null)

onMounted(async () => {
  savedSession.value = loadBingoSession()
  try {
    await bank.loadPacks()
    if (!selectedPackId.value && bank.packs.value[0]) {
      selectedPackId.value = bank.packs.value[0].id
    }
  } catch {
    toast.error('Gagal memuat Bank Soal dari penyimpanan browser.')
  }
})

const selectedPack = computed(
  () => bank.packs.value.find((p) => p.id === selectedPackId.value) ?? null,
)

async function startGame(): Promise<void> {
  const pack = selectedPack.value
  if (!pack || pack.questions.length === 0) {
    toast.error('Pilih paket soal yang memiliki minimal 1 soal.')
    return
  }
  const cleanTeams = teams.value
    .map((name, idx) => name.trim() || `Kelompok ${idx + 1}`)
    .slice(0, 3)

  const session = createBingoSession(pack, {
    packId: pack.id,
    packTitle: pack.title,
    teams: cleanTeams,
    gridSize: gridSize.value,
    winMode: winMode.value,
    shuffleQuestions: shuffleQuestions.value,
    timerSeconds: timerSeconds.value,
  })
  saveBingoSession(session)
  await router.push('/main/bingo-strategi/papan')
}

async function resumeSavedSession(): Promise<void> {
  await router.push('/main/bingo-strategi/papan')
}

function discardSavedSession(): void {
  clearBingoSession()
  savedSession.value = null
}
</script>

<template>
  <div class="space-y-6">
    <section class="flex flex-wrap items-end justify-between gap-4">
      <div class="space-y-1">
        <h1 class="text-2xl font-bold tracking-tight">
          Pengaturan Bingo Strategi
        </h1>
        <p class="text-sm text-muted-foreground">
          Rebut petak strategi 3×3 atau 4×4 untuk membentuk garis mendatar,
          menurun, atau diagonal sekaligus menghadang garis lawan!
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
            Ada sesi Bingo Strategi yang belum selesai ({{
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
        <CardTitle class="flex items-center gap-2">
          <Grid2x2 class="size-5" />
          Konfigurasi Papan Bingo
        </CardTitle>
        <CardDescription>
          Papan {{ gridSize }}×{{ gridSize }} (maks 3 kelompok; bonus +300 tiap
          garis Bingo lengkap).
        </CardDescription>
      </CardHeader>
      <CardContent>
        <div class="space-y-6">
          <PackSelectorGrid
            v-model:selected-id="selectedPackId"
            :packs="bank.packs.value"
          />

          <TeamSetupList v-model:teams="teams" />

          <BingoOptionsGrid
            v-model:grid-size="gridSize"
            v-model:win-mode="winMode"
            v-model:timer-seconds="timerSeconds"
            v-model:shuffle-questions="shuffleQuestions"
          />
        </div>
      </CardContent>
      <CardFooter>
        <Button
          type="button"
          class="w-full"
          size="lg"
          data-testid="start-bingo-btn"
          :disabled="!selectedPack || selectedPack.questions.length === 0"
          @click="startGame"
        >
          <Play class="size-4" />
          Mulai Bingo Strategi di Proyektor
        </Button>
      </CardFooter>
    </Card>
  </div>
</template>
