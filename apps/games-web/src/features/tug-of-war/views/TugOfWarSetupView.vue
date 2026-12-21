<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ArrowRight, BookOpen, Play, RotateCcw, Swords } from '@lucide/vue'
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
import type { TimerPreset } from '@/features/mystery-box/domain/types'
import { useQuestionBank } from '@/features/question-bank/composables/useQuestionBank'
import TugOptionsGrid from '../components/TugOptionsGrid.vue'
import { createTugOfWarSession } from '../domain/engine'
import {
  clearTugOfWarSession,
  loadTugOfWarSession,
  saveTugOfWarSession,
} from '../domain/session-storage'
import type { TugMode, TugOfWarSession } from '../domain/types'

const router = useRouter()
const bank = useQuestionBank()

const selectedPackId = ref('')
const leftTeamName = ref('Kubu Kiri')
const rightTeamName = ref('Kubu Kanan')
const mode = ref<TugMode>('REBUTAN')
const targetPulls = ref(4)
const timerSeconds = ref<TimerPreset>(30)
const shuffleQuestions = ref(true)
const savedSession = ref<TugOfWarSession | null>(null)

onMounted(async () => {
  savedSession.value = loadTugOfWarSession()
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

  const session = createTugOfWarSession(pack, {
    packId: pack.id,
    packTitle: pack.title,
    leftTeamName: leftTeamName.value.trim() || 'Kubu Kiri',
    rightTeamName: rightTeamName.value.trim() || 'Kubu Kanan',
    mode: mode.value,
    targetPulls: targetPulls.value,
    shuffleQuestions: shuffleQuestions.value,
    timerSeconds: timerSeconds.value,
  })
  saveTugOfWarSession(session)
  await router.push('/main/tarik-tambang/papan')
}

async function resumeSavedSession(): Promise<void> {
  await router.push('/main/tarik-tambang/papan')
}

function discardSavedSession(): void {
  clearTugOfWarSession()
  savedSession.value = null
}
</script>

<template>
  <div class="space-y-6">
    <section class="flex flex-wrap items-end justify-between gap-4">
      <div class="space-y-1">
        <h1 class="text-2xl font-bold tracking-tight">
          Pengaturan Tarik Tambang Kuis
        </h1>
        <p class="text-sm text-muted-foreground">
          Bagi kelas menjadi 2 kubu besar dan adu cepat menjawab soal untuk
          menarik bendera tali melewati garis kemenangan.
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
            Ada sesi Tarik Tambang yang belum selesai ({{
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
          <Swords class="size-5" />
          Konfigurasi Tarik Tambang
        </CardTitle>
        <CardDescription>
          {{ selectedPack?.questions.length ?? 0 }} soal siap dipakai adu tarik
          tambang ({{ targetPulls }} tarikan untuk menang).
        </CardDescription>
      </CardHeader>
      <CardContent>
        <div class="space-y-6">
          <PackSelectorGrid
            v-model:selected-id="selectedPackId"
            :packs="bank.packs.value"
          />

          <TugOptionsGrid
            v-model:left-team-name="leftTeamName"
            v-model:right-team-name="rightTeamName"
            v-model:mode="mode"
            v-model:target-pulls="targetPulls"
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
          data-testid="start-tug-btn"
          :disabled="!selectedPack || selectedPack.questions.length === 0"
          @click="startGame"
        >
          <Play class="size-4" />
          Mulai Tarik Tambang di Proyektor
        </Button>
      </CardFooter>
    </Card>
  </div>
</template>
