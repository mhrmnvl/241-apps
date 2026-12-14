<script setup lang="ts">
import { FormattedNumberInput } from '@mts241alikhlash/ui'
import {
  SUMATIF_TYPES,
  SUMATIF_TYPE_LABELS,
  type SumatifShares,
  type SumatifType,
} from '../types'

defineProps<{
  shares: SumatifShares
  sharesTotal: number
  sharesValid: boolean
}>()

const emit = defineEmits<{
  update: [type: SumatifType, value: string | number | null | undefined]
}>()
</script>

<template>
  <div class="space-y-2 rounded-md border p-3">
    <span class="block text-control font-medium text-muted-foreground">
      Rincian Sumatif
    </span>
    <div class="grid grid-cols-2 gap-2">
      <label
        v-for="type in SUMATIF_TYPES"
        :key="type"
        class="flex items-center gap-2 text-control"
      >
        <span class="w-20 shrink-0">{{ SUMATIF_TYPE_LABELS[type] }}</span>
        <FormattedNumberInput
          :model-value="shares[type]"
          :aria-label="`Bagian ${SUMATIF_TYPE_LABELS[type]} dalam Sumatif`"
          numeric
          suffix="%"
          :max-digits="3"
          class="text-right"
          @update:model-value="(next) => emit('update', type, next)"
        />
      </label>
    </div>
    <p
      class="text-control"
      :class="sharesValid ? 'text-muted-foreground' : 'text-destructive'"
    >
      <template v-if="sharesTotal === 0">
        Kosongkan semua agar Sumatif menjadi rata-rata semua penilaian harian,
        tugas, praktikum, dan ASTS, dengan nilai kosong dihitung 0.
      </template>
      <template v-else-if="sharesValid">
        Sumatif dihitung dari rata-rata tiap jenis sesuai bagiannya. Ke RDM,
        Sumatif dikirim per penilaian bila bagian tiap jenis sebanding dengan
        jumlah penilaiannya, per jenis bila bagiannya sama, atau sebagai satu
        nilai bila berbeda.
      </template>
      <template v-else>
        Rincian Sumatif harus total 100%, sekarang {{ sharesTotal }}%.
      </template>
    </p>
  </div>
</template>
