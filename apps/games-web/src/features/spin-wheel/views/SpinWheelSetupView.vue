<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ArrowRight, BookOpen, Dices, Play, RotateCcw } from '@lucide/vue'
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
import SetupOptionsGrid from '@/features/mystery-box/components/SetupOptionsGrid.vue'
import TeamSetupList from '@/features/mystery-box/components/TeamSetupList.vue'
import type { TimerPreset } from '@/features/mystery-box/domain/types'
import { useQuestionBank } from '@/features/question-bank/composables/useQuestionBank'
import { createSpinWheelSession } from '../domain/engine'
import {
  clearSpinWheelSession,
  loadSpinWheelSession,
  saveSpinWheelSession,
} from '../domain/session-storage'
import type { SpinWheelSession } from '../domain/types'

const router = useRouter()
const bank = useQuestionBank()

const selectedPackId = ref('')
const teams = ref<string[]>(['Tim A', 'Tim B'])
const questionLimit = ref<number | null>(null)
const basePointsText = ref('100')
const timerSeconds = ref<TimerPreset>(30)
const enableSurprises = ref(true)
const shuffleQuestions = ref(true)
const savedSession = ref<SpinWheelSession | null>(null)

onMounted(async () => {
  savedSession.value = loadSpinWheelSession()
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

const activeQuestionCount = computed(() => {
  const total = selectedPack.value?.questions.length ?? 0
  if (questionLimit.value === null) return total
  return Math.min(total, questionLimit.value)
})

async function startGame(): Promise<void> {
  const pack = selectedPack.value
  if (!pack || pack.questions.length === 0) {
    toast.error('Pilih paket soal yang memiliki minimal 1 soal.')
    return
  }
  const cleanTeams = teams.value
    .map((name, idx) => name.trim() || `Kelompok ${idx + 1}`)
    .slice(0, 4)
  const parsedPoints = Number.parseInt(basePointsText.value, 10)
  const basePoints =
    Number.isFinite(parsedPoints) && parsedPoints > 0 ? parsedPoints : 100

  const session = createSpinWheelSession(pack, {
    packId: pack.id,
    packTitle: pack.title,
    teams: cleanTeams,
    questionLimit: questionLimit.value,
    shuffleQuestions: shuffleQuestions.value,
    enableSurprises: enableSurprises.value,
    basePoints,
    timerSeconds: timerSeconds.value,
  })
  saveSpinWheelSession(session)
  await router.push('/main/roda-putar/papan')
}

async function resumeSavedSession(): Promise<void> {
  await router.push('/main/roda-putar/papan')
}

function discardSavedSession(): void {
  clearSpinWheelSession()
  savedSession.value = null
}
</script>

<template>
  <div class="space-y-6">
    <section class="flex flex-wrap items-end justify-between gap-4">
      <div class="space-y-1">
        <h1 class="text-2xl font-bold tracking-tight">
          Pengaturan Roda Putar Soal
        </h1>
        <p class="text-sm text-muted-foreground">
          Putar roda keberuntungan untuk menentukan poin 1×, 2×, 3× Jackpot,
          soal Rebutan, atau kartu kejutan memakai Bank Soal yang sama.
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
            Ada sesi Roda Putar yang belum selesai ({{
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
          <Dices class="size-5" />
          Konfigurasi Roda Putar
        </CardTitle>
        <CardDescription>
          Roda berisi 8 segmen taruhan dengan {{ activeQuestionCount }} soal
          siap diputar.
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
            v-model:shuffle-boxes="shuffleQuestions"
          />
        </div>
      </CardContent>
      <CardFooter>
        <Button
          type="button"
          class="w-full"
          size="lg"
          data-testid="start-spin-btn"
          :disabled="!selectedPack || selectedPack.questions.length === 0"
          @click="startGame"
        >
          <Play class="size-4" />
          Mulai Roda Putar di Proyektor
        </Button>
      </CardFooter>
    </Card>
  </div>
</template>
