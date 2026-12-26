<script setup lang="ts">
import { formatDate, todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { reportsService } from '../services/reportsService'
import { queryKeys } from '@/shared/queryKeys'

defineProps<{
  title: string
  subtitle?: string
  fundLabel?: string
}>()

const { data: letterhead, isError } = useQuery({
  queryKey: queryKeys.reportsLetterhead,
  queryFn: () => reportsService.getLetterhead(),
  staleTime: 5 * 60_000,
})

watch(
  isError,
  (failed) => {
    if (!failed) return
    toast.error(
      'Kop laporan gagal dimuat. Muat ulang halaman sebelum mencetak.',
    )
  },
  { immediate: true },
)

const codesLine = computed(() => {
  const parts: string[] = []
  if (letterhead.value?.nsm) parts.push(`NSM: ${letterhead.value.nsm}`)
  if (letterhead.value?.npsn) parts.push(`NPSN: ${letterhead.value.npsn}`)
  return parts.join(' | ')
})

const printedDate = computed(() => formatDate(todayWib()))
</script>

<template>
  <header
    class="mb-4 space-y-2 border-b border-border pb-3 text-foreground"
    data-testid="report-print-header"
  >
    <div class="border-b-2 border-foreground pb-2 text-center">
      <p class="text-lg font-semibold uppercase tracking-wide">
        {{ letterhead?.name }}
      </p>
      <p
        v-if="letterhead?.address"
        class="text-control text-muted-foreground"
      >
        {{ letterhead.address }}
      </p>
      <p
        v-if="codesLine"
        class="text-control text-muted-foreground tabular-nums"
      >
        {{ codesLine }}
      </p>
    </div>

    <div
      class="flex flex-wrap items-baseline justify-between gap-2 pt-1 text-control"
    >
      <div>
        <h2 class="text-base font-semibold">{{ title }}</h2>
        <p
          v-if="subtitle"
          class="text-muted-foreground"
        >
          {{ subtitle }}
        </p>
        <p
          v-if="fundLabel"
          class="text-muted-foreground"
        >
          {{ fundLabel }}
        </p>
      </div>
      <span class="text-muted-foreground tabular-nums">
        Dicetak: {{ printedDate }}
      </span>
    </div>
  </header>
</template>
