<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  formatDateRange,
  formatNumber,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import ToolCard from '@/shared/components/ToolCard.vue'
import type { AdmissionWave } from '../types'
import { ADMISSION_URL } from '../utils/publicLinks'

defineProps<{ waves: AdmissionWave[] | null }>()

function seatsText(seats: number): string {
  return seats > 0 ? `${formatNumber(seats)} kursi` : 'Sudah penuh'
}
</script>

<template>
  <ToolCard
    title="Jadwal dan biaya"
    class="admission-card"
  >
    <p
      v-if="!waves"
      class="section-lead"
    >
      Jadwal dan biayanya bisa dilihat di situs PPDB.
    </p>
    <p
      v-else-if="waves.length === 0"
      class="section-lead"
    >
      Pendaftaran sedang ditutup. Belum ada gelombang yang dibuka.
    </p>
    <div
      v-for="(wave, place) in waves ?? []"
      :key="place"
      class="admission-wave"
    >
      <h4 class="admission-title">{{ wave.name }}</h4>
      <p v-if="wave.academicYear">Tahun ajaran {{ wave.academicYear }}</p>
      <dl>
        <div>
          <dt>Dibuka</dt>
          <dd>{{ formatDateRange(wave.startDate, wave.endDate, 'long') }}</dd>
        </div>
        <div>
          <dt>Tersisa</dt>
          <dd>{{ seatsText(wave.remainingQuota) }}</dd>
        </div>
        <div>
          <dt>Biaya pendaftaran</dt>
          <dd>
            {{
              wave.registrationFee > 0
                ? formatRupiah(wave.registrationFee)
                : 'Gratis'
            }}
          </dd>
        </div>
      </dl>
    </div>
    <div class="admission-action">
      <Button
        as="a"
        :href="ADMISSION_URL"
        target="_blank"
        rel="noopener noreferrer"
      >
        Buka situs PPDB
      </Button>
      <p
        class="marker-note admission-note"
        aria-hidden="true"
      >
        dari rumah
      </p>
    </div>
  </ToolCard>
</template>
