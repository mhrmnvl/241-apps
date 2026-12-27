<script setup lang="ts">
import { useQuery } from '@tanstack/vue-query'
import { DatePicker } from '@mts241alikhlash/ui'
import {
  formatRupiah,
  todayWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { queryKeys } from '@/shared/queryKeys'
import { finesService } from '../services/finesService'

const today = todayWib()
const fromDate = ref(`${today.slice(0, 7)}-01`)
const toDate = ref(today)
const range = computed(() => ({
  fromDate: fromDate.value,
  toDate: toDate.value,
}))

const { data, isError } = useQuery({
  queryKey: queryKeys.finesCollected(range),
  queryFn: () => finesService.collected(range.value),
})
</script>

<template>
  <section
    aria-label="Denda diterima"
    class="mb-4 flex flex-wrap items-center gap-x-4 gap-y-2 rounded-md border p-3 text-sm"
  >
    <span class="text-muted-foreground">Denda diterima</span>
    <div class="flex items-center gap-2">
      <DatePicker
        v-model="fromDate"
        :max-date="toDate"
      />
      <span>s.d.</span>
      <DatePicker
        v-model="toDate"
        :min-date="fromDate"
      />
    </div>
    <p
      v-if="isError"
      role="alert"
      class="text-destructive"
    >
      Jumlah denda diterima belum dapat dimuat.
    </p>
    <p v-else-if="data">
      <strong>{{ formatRupiah(data.totalRupiah) }}</strong>
      dari {{ data.fineCount }} denda. Setorkan ke bendahara.
    </p>
  </section>
</template>
