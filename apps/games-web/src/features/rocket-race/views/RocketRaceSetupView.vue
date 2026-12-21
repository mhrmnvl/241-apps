<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ArrowRight, BookOpen, Play, Rocket, RotateCcw } from '@lucide/vue'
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
import RocketOptionsGrid from '../components/RocketOptionsGrid.vue'
import { createRocketRaceSession } from '../domain/engine'
import {
  clearRocketRaceSession,
  loadRocketRaceSession,
  saveRocketRaceSession,
} from '../domain/session-storage'
import type { RocketMode, RocketRaceSession } from '../domain/types'

const router = useRouter()
const bank = useQuestionBank()

const selectedPackId = ref('')
const teams = ref<string[]>(['Roket A', 'Roket B', 'Roket C'])
const mode = ref<RocketMode>('TURN')
const targetSteps = ref(5)
const timerSeconds = ref<TimerPreset>(30)
const turboStreak = ref(true)
const shuffleQuestions = ref(true)
const savedSession = ref<RocketRaceSession | null>(null)

onMounted(async () => {
  savedSession.value = loadRocketRaceSession()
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
    .map((name, idx) => name.trim() || `Roket ${idx + 1}`)
    .slice(0, 4)

  const session = createRocketRaceSession(pack, {
    packId: pack.id,
    packTitle: pack.title,
    teams: cleanTeams,
    mode: mode.value,
    targetSteps: targetSteps.value,
    turboStreak: turboStreak.value,
    shuffleQuestions: shuffleQuestions.value,
    timerSeconds: timerSeconds.value,
  })
  saveRocketRaceSession(session)
  await router.push('/main/balap-roket/papan')
}

async function resumeSavedSession(): Promise<void> {
  await router.push('/main/balap-roket/papan')
}

function discardSavedSession(): void {
  clearRocketRaceSession()
  savedSession.value = null
}
</script>

<template>
  <div class="space-y-6">
    <section class="flex flex-wrap items-end justify-between gap-4">
      <div class="space-y-1">
        <h1 class="text-2xl font-bold tracking-tight">
          Pengaturan Balap Roket Kuis
        </h1>
        <p class="text-sm text-muted-foreground">
          Adu cepat 2–4 roket kelompok meluncur di lintasan menuju garis finis.
          Benar 2× beruntun mengaktifkan Turbo Streak!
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
            Ada sesi Balap Roket yang belum selesai ({{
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
          <Rocket class="size-5" />
          Konfigurasi Lintasan Balap
        </CardTitle>
        <CardDescription>
          {{ selectedPack?.questions.length ?? 0 }} soal siap dipakai meluncur
          menuju {{ targetSteps }} langkah finis.
        </CardDescription>
      </CardHeader>
      <CardContent>
        <div class="space-y-6">
          <PackSelectorGrid
            v-model:selected-id="selectedPackId"
            :packs="bank.packs.value"
          />

          <TeamSetupList v-model:teams="teams" />

          <RocketOptionsGrid
            v-model:mode="mode"
            v-model:target-steps="targetSteps"
            v-model:timer-seconds="timerSeconds"
            v-model:turbo-streak="turboStreak"
            v-model:shuffle-questions="shuffleQuestions"
          />
        </div>
      </CardContent>
      <CardFooter>
        <Button
          type="button"
          class="w-full"
          size="lg"
          data-testid="start-rocket-btn"
          :disabled="!selectedPack || selectedPack.questions.length === 0"
          @click="startGame"
        >
          <Play class="size-4" />
          Mulai Balap Roket di Proyektor
        </Button>
      </CardFooter>
    </Card>
  </div>
</template>
