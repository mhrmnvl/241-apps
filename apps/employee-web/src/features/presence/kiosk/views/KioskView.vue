<script setup lang="ts">
import { errorSentence } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { CloudOff, Loader2, ScanLine } from '@lucide/vue'
import { useScanQueue } from '../composables/useScanQueue'
import { useServerClock } from '../composables/useServerClock'
import { kioskService } from '../services/kioskService'
import type { ScanResult } from '../types'
import KioskPairingView from './KioskPairingView.vue'

const CLOCK_SYNC_MS = 5 * 60_000
const FLUSH_RETRY_MS = 30_000
const FEEDBACK_MS = 4_000

const paired = ref(kioskService.isPaired())
const queue = useScanQueue()
const clock = useServerClock()

const buffer = ref('')
const busy = ref(false)
const lastResult = ref<ScanResult | null>(null)
const lastQueued = ref(false)
const scannerInput = ref<HTMLInputElement | null>(null)

let feedbackTimer: number | undefined
let clockTimer: number | undefined
let flushTimer: number | undefined
let active = true
const waitingCodes: string[] = []

function refocus() {
  scannerInput.value?.focus()
}

async function onScan() {
  const code = buffer.value.trim()
  buffer.value = ''
  if (!code || !paired.value || waitingCodes.includes(code)) return

  waitingCodes.push(code)
  if (busy.value) return
  busy.value = true
  try {
    while (waitingCodes[0]) {
      await sendScan(waitingCodes[0])
      waitingCodes.shift()
    }
  } finally {
    busy.value = false
    refocus()
  }
}

async function sendScan(code: string) {
  const { result, queued } = await kioskService.submit(code, clock, queue)
  lastResult.value = result
  lastQueued.value = queued

  window.clearTimeout(feedbackTimer)
  feedbackTimer = window.setTimeout(() => {
    lastResult.value = null
  }, FEEDBACK_MS)

  if (!queued) void flush()
}

async function flush() {
  if (!paired.value) return
  await kioskService.flush(queue)
}

function onBackOnline() {
  void flush()
}

async function syncClock() {
  if (!paired.value) return
  await kioskService.syncClock(clock)
}

function onPaired() {
  paired.value = kioskService.isPaired()
  void syncClock()
  refocus()
}

const accepted = computed(
  () => lastResult.value?.outcome === 'ACCEPTED' && !lastQueued.value,
)
const duplicate = computed(() => lastResult.value?.outcome === 'DUPLICATE')
const rejected = computed(
  () => lastResult.value?.outcome.startsWith('REJECTED') ?? false,
)

const headline = computed(() => {
  if (!lastResult.value) return ''
  if (lastQueued.value) return 'Tersimpan – menunggu koneksi'
  if (duplicate.value) return 'Sudah tercatat'
  if (rejected.value) {
    const reason = lastResult.value.rejectionReason ?? 'Kartu ditolak'
    return errorSentence(reason, {}) ?? reason
  }
  return lastResult.value.direction === 'CHECK_OUT' ? 'Pulang' : 'Masuk'
})

const subline = computed(() => {
  const result = lastResult.value
  if (!result || rejected.value || lastQueued.value) return ''
  if (result.dayStatus === 'LATE') {
    return `Terlambat ${result.lateMinutes} menit`
  }
  if (result.dayStatus === 'NOT_EXPECTED') return 'Hari ini bukan hari kerja'
  return 'Tepat waktu'
})

onMounted(async () => {
  await kioskService.migrateLegacyToken()
  if (!active) return
  paired.value = kioskService.isPaired()
  void syncClock()
  void queue.refreshCount()
  void flush()
  clockTimer = window.setInterval(() => void syncClock(), CLOCK_SYNC_MS)
  flushTimer = window.setInterval(() => void flush(), FLUSH_RETRY_MS)
  window.addEventListener('online', onBackOnline)
  refocus()
})

onUnmounted(() => {
  active = false
  window.clearInterval(clockTimer)
  window.clearInterval(flushTimer)
  window.clearTimeout(feedbackTimer)
  window.removeEventListener('online', onBackOnline)
})
</script>

<template>
  <KioskPairingView
    v-if="!paired"
    @paired="onPaired"
  />

  <div
    v-else
    class="relative flex min-h-screen flex-col items-center justify-center bg-slate-950 p-8"
    @click="refocus"
  >
    <input
      ref="scannerInput"
      v-model="buffer"
      class="absolute -left-[9999px]"
      autocomplete="off"
      @keyup.enter="void onScan()"
      @blur="refocus"
    />

    <div
      v-if="queue.pendingCount.value > 0"
      class="absolute right-6 top-6 flex items-center gap-2 rounded-full bg-warning px-4 py-2 text-sm font-semibold text-warning-foreground"
    >
      <CloudOff class="h-4 w-4" />
      {{ queue.pendingCount.value }} scan menunggu koneksi
    </div>

    <div
      v-if="busy"
      class="flex flex-col items-center gap-4 text-slate-400"
    >
      <Loader2 class="h-16 w-16 animate-spin" />
    </div>

    <div
      v-else-if="lastResult"
      class="flex w-full max-w-2xl flex-col items-center gap-6 rounded-2xl p-12 text-center"
      :class="{
        'bg-success-soft ring-4 ring-success': accepted,
        'bg-slate-800 ring-4 ring-slate-600': duplicate || lastQueued,
        'bg-destructive-soft ring-4 ring-destructive': rejected,
      }"
    >
      <img
        v-if="lastResult.person?.photoUrl"
        :src="lastResult.person.photoUrl"
        alt=""
        class="h-32 w-32 rounded-full object-cover"
      />
      <div class="space-y-2">
        <p
          v-if="lastResult.person"
          class="text-5xl font-semibold text-white"
        >
          {{ lastResult.person.displayName ?? 'Tanpa nama' }}
        </p>
        <p
          class="text-3xl font-semibold"
          :class="{
            'text-success': accepted,
            'text-slate-300': duplicate || lastQueued,
            'text-destructive': rejected,
          }"
        >
          {{ headline }}
        </p>
        <p
          v-if="subline"
          class="text-xl text-slate-200"
        >
          {{ subline }}
        </p>
      </div>
    </div>

    <div
      v-else
      class="flex flex-col items-center gap-6 text-slate-500"
    >
      <ScanLine class="h-24 w-24" />
      <p class="text-3xl font-medium">Tempelkan kartu Anda</p>
    </div>
  </div>
</template>
