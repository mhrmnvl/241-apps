<script setup lang="ts">
import {
  formatDateRange,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { CalendarDays } from '@lucide/vue'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { useInView } from '../composables/useInView'
import type { ActiveWaveDto } from '../types'

const props = defineProps<{
  waves: ActiveWaveDto[]
  loading: boolean
}>()

const DAY = 24 * 60 * 60 * 1000

function clamp(value: number): number {
  return Math.min(Math.max(value, 0), 100)
}

const waveCards = computed(() => {
  const now = Date.now()
  return props.waves.map((wave) => {
    const end = new Date(wave.endDate).getTime()
    const daysLeft = Math.ceil((end - now) / DAY)
    return {
      ...wave,
      dateRange: formatDateRange(wave.startDate, wave.endDate, 'long'),
      registrationFeeLabel: formatRupiah(wave.registrationFee),
      daysLeftLabel:
        daysLeft > 1 ? `Tersisa ${daysLeft} hari` : 'Hari terakhir pendaftaran',
      quotaPercent:
        wave.quota > 0 ? clamp((wave.remainingQuota / wave.quota) * 100) : 0,
    }
  })
})

const { target, visible } = useInView()
</script>

<template>
  <section
    :ref="target"
    class="scroll-mt-14 bg-white py-14 sm:py-20"
  >
    <div class="mx-auto w-full max-w-7xl px-4 sm:px-6 lg:px-8">
      <div class="grid gap-4 lg:grid-cols-[1.2fr_0.8fr] lg:items-end lg:gap-6">
        <h2
          class="max-w-xl font-[Georgia,serif] text-4xl leading-[1.1] font-normal tracking-tight text-[#203f73] sm:text-5xl"
        >
          Jadwal dan biaya pendaftaran
        </h2>
        <p class="max-w-md text-sm leading-7 text-slate-700">
          Lihat kapan pendaftaran dibuka, berapa kursi yang tersedia, dan
          biayanya. Kursi baru menjadi milikmu setelah pembayaran kami
          konfirmasi, jadi selesaikan pembayaran lebih awal.
        </p>
      </div>

      <div
        v-if="loading"
        role="status"
        class="mt-10 space-y-4 border-t border-[#203f73]/25 pt-6"
      >
        <p class="text-sm text-slate-600">Memuat gelombang pendaftaran...</p>
        <div
          v-for="skeleton in 2"
          :key="skeleton"
          class="h-14 animate-pulse rounded-lg bg-slate-100"
        />
      </div>

      <div
        v-else-if="waveCards.length === 0"
        class="mt-10 border-t border-[#203f73]/25 py-10 text-slate-700"
      >
        <CalendarDays
          class="size-7 text-[#203f73]"
          aria-hidden="true"
        />
        <p class="mt-3 text-base font-semibold text-[#203f73]">
          Belum ada gelombang pendaftaran yang sedang dibuka
        </p>
        <p class="mt-1 text-sm text-slate-600">
          Pantau kembali halaman ini atau hubungi panitia PPDB MTs Persis 241
          Al-Ikhlash untuk jadwal gelombang berikutnya.
        </p>
      </div>

      <ul
        v-else
        class="mt-10 grid gap-4 sm:grid-cols-2 lg:grid-cols-3"
      >
        <li
          v-for="(wave, index) in waveCards"
          :key="wave.id"
          class="flex flex-col justify-between rounded-2xl border border-[#203f73]/15 bg-[#f5f2e9] p-6 transition duration-500 ease-out"
          :class="
            visible ? 'translate-y-0 opacity-100' : 'translate-y-4 opacity-0'
          "
          :style="{ transitionDelay: `${Math.min(index, 4) * 70}ms` }"
        >
          <div class="space-y-3">
            <div class="flex items-start justify-between gap-2">
              <div>
                <p
                  v-if="wave.academicYear"
                  class="text-xs font-medium text-[#836d29]"
                >
                  Tahun Ajaran {{ wave.academicYear }}
                </p>
                <h3 class="text-lg font-semibold text-[#203f73]">
                  {{ wave.name }}
                </h3>
              </div>
              <span
                class="rounded-full bg-white px-3 py-1 text-xs font-semibold text-[#203f73]"
              >
                {{ wave.daysLeftLabel }}
              </span>
            </div>

            <p class="text-sm text-slate-700">{{ wave.dateRange }}</p>
            <p class="text-2xl font-bold text-[#203f73]">
              {{ wave.registrationFeeLabel }}
            </p>
            <p
              v-if="wave.description"
              class="text-xs leading-5 text-slate-600"
            >
              {{ wave.description }}
            </p>
          </div>

          <div class="mt-6 space-y-2">
            <div
              class="flex items-center justify-between text-xs text-slate-600"
            >
              <span>Sisa kuota</span>
              <span class="font-semibold text-[#203f73]">
                {{ wave.remainingQuota }} / {{ wave.quota }} kursi
              </span>
            </div>
            <div class="h-2 overflow-hidden rounded-full bg-white">
              <div
                class="h-full rounded-full bg-[#203f73]"
                :style="{ width: `${wave.quotaPercent}%` }"
              />
            </div>
            <RouterLink
              to="/login"
              class="mt-3 inline-flex min-h-11 w-full items-center justify-center rounded-lg bg-[#203f73] px-4 text-sm font-semibold text-white hover:bg-[#162d53]"
            >
              Daftar di gelombang ini
            </RouterLink>
          </div>
        </li>
      </ul>
    </div>
  </section>
</template>
