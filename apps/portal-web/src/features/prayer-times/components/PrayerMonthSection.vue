<script setup lang="ts">
import { ChevronLeft, ChevronRight, Printer } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { PrayerDay } from '@/shared/utils/prayerCalendar'
import PartUnavailable from '@/shared/components/PartUnavailable.vue'
import PrayerMonthTable from './PrayerMonthTable.vue'

defineProps<{
  title: string
  hijriMonths: string
  days: PrayerDay[]
  today: string
  hijriDate: (day: string) => string | null
  schoolName: string
  place: string
  hasBefore: boolean
  hasAfter: boolean
  isError: boolean
}>()
const emit = defineEmits<{ move: [step: number]; print: []; retry: [] }>()
</script>

<template>
  <section
    id="sebulan"
    class="prayer-month"
    aria-labelledby="prayer-month-heading"
  >
    <p class="month-print-only month-school">
      {{ schoolName }}
    </p>
    <div class="month-bar">
      <Button
        size="icon"
        class="marker-icon"
        type="button"
        aria-label="Bulan sebelumnya"
        :disabled="!hasBefore"
        @click="emit('move', -1)"
      >
        <ChevronLeft aria-hidden="true" />
      </Button>
      <div
        class="month-name"
        aria-live="polite"
      >
        <h2
          id="prayer-month-heading"
          class="landing-heading"
        >
          <span class="month-print-only">Jadwal salat{{ ' ' }}</span
          >{{ title }}
        </h2>
        <p>{{ hijriMonths || '\u00a0' }}</p>
      </div>
      <Button
        size="icon"
        class="marker-icon"
        type="button"
        aria-label="Bulan berikutnya"
        :disabled="!hasAfter"
        @click="emit('move', 1)"
      >
        <ChevronRight aria-hidden="true" />
      </Button>
      <Button
        v-if="days.length"
        type="button"
        variant="outline"
        class="month-print"
        @click="emit('print')"
      >
        <Printer aria-hidden="true" />
        Cetak bulan ini
      </Button>
    </div>
    <p
      v-if="place"
      class="month-print-only"
    >
      {{ place }}
    </p>
    <PrayerMonthTable
      v-if="days.length"
      :label="`Jadwal salat ${title}`"
      :days="days"
      :today="today"
      :hijri-date="hijriDate"
    />
    <div
      v-else
      class="month-state"
    >
      <PartUnavailable
        v-if="isError"
        :subject="`Jadwal ${title}`"
        :retry="() => emit('retry')"
      />
      <p
        v-else
        role="status"
      >
        Memuat jadwal sebulan...
      </p>
    </div>
    <p class="month-note">Dihitung dengan hisab Persis Times.</p>
  </section>
</template>
