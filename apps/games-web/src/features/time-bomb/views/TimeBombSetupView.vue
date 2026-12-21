<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ArrowRight, BookOpen, Flame, Play, RotateCcw } from '@lucide/vue'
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
import { useQuestionBank } from '@/features/question-bank/composables/useQuestionBank'
import TimeBombOptionsGrid from '../components/TimeBombOptionsGrid.vue'
import { createTimeBombSession } from '../domain/engine'
import {
  clearTimeBombSession,
  loadTimeBombSession,
  saveTimeBombSession,
} from '../domain/session-storage'
import type { BombFusePreset, TimeBombSession } from '../domain/types'

const router = useRouter()
const bank = useQuestionBank()

const selectedPackId = ref('')
const teams = ref<string[]>(['Tim A', 'Tim B', 'Tim C'])
const totalRounds = ref<number | null>(3)
const fuseSeconds = ref<BombFusePreset>(60)
const secretFuse = ref(false)
const bombPenalty = ref<number>(50)
const shuffleQuestions = ref(true)
const savedSession = ref<TimeBombSession | null>(null)

onMounted(async () => {
  savedSession.value = loadTimeBombSession()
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
    .slice(0, 4)

  const session = createTimeBombSession(pack, {
    packId: pack.id,
    packTitle: pack.title,
    teams: cleanTeams,
    totalRounds: totalRounds.value,
    fuseSeconds: fuseSeconds.value,
    secretFuse: secretFuse.value,
    shuffleQuestions: shuffleQuestions.value,
    basePoints: 100,
    bombPenalty: bombPenalty.value,
  })
  saveTimeBombSession(session)
  await router.push('/main/bom-waktu/papan')
}

async function resumeSavedSession(): Promise<void> {
  await router.push('/main/bom-waktu/papan')
}

function discardSavedSession(): void {
  clearTimeBombSession()
  savedSession.value = null
}
</script>

<template>
  <div class="space-y-6">
    <section class="flex flex-wrap items-end justify-between gap-4">
      <div class="space-y-1">
        <h1 class="text-2xl font-bold tracking-tight">
          Pengaturan Bom Waktu Kuis
        </h1>
        <p class="text-sm text-muted-foreground">
          Jawab cepat estafet! Setiap jawaban benar langsung mengoper bom ke
          kelompok berikutnya sebelum sumbu meledak.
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
            Ada sesi Bom Waktu yang belum selesai ({{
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
          <Flame class="size-5" />
          Konfigurasi Bom Waktu
        </CardTitle>
        <CardDescription>
          {{ selectedPack?.questions.length ?? 0 }} soal siap dipakai estafet
          cepat.
        </CardDescription>
      </CardHeader>
      <CardContent>
        <div class="space-y-6">
          <PackSelectorGrid
            v-model:selected-id="selectedPackId"
            :packs="bank.packs.value"
          />

          <TeamSetupList v-model:teams="teams" />

          <TimeBombOptionsGrid
            v-model:total-rounds="totalRounds"
            v-model:fuse-seconds="fuseSeconds"
            v-model:secret-fuse="secretFuse"
            v-model:bomb-penalty="bombPenalty"
            v-model:shuffle-questions="shuffleQuestions"
          />
        </div>
      </CardContent>
      <CardFooter>
        <Button
          type="button"
          class="w-full"
          size="lg"
          data-testid="start-bomb-btn"
          :disabled="!selectedPack || selectedPack.questions.length === 0"
          @click="startGame"
        >
          <Play class="size-4" />
          Mulai Bom Waktu di Proyektor
        </Button>
      </CardFooter>
    </Card>
  </div>
</template>
