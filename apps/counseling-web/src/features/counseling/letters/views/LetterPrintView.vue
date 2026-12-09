<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Printer } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import CounselingLetterPrintDocument from '../components/CounselingLetterPrintDocument.vue'
import { useLetterDetail } from '../composables/useLetterDetail'

const route = useRoute()
const router = useRouter()
const letterId = computed(() => String(route.params.id ?? ''))
const { letter, isPending, isError, refetch } = useLetterDetail(letterId)

useBreadcrumbs(() => [
  { title: 'Surat Internal', href: '/letters' },
  {
    title: letter.value?.letterNumber ?? letter.value?.subject ?? 'Detail',
    href: `/letters/${letterId.value}`,
  },
  { title: 'Cetak Surat' },
])

function triggerPrint() {
  if (typeof window.print === 'function') {
    window.print()
  }
}
</script>

<template>
  <div class="space-y-4 pb-8 print:space-y-0 print:pb-0">
    <div
      data-print-hide
      class="flex flex-wrap items-center justify-between gap-3 rounded-md border bg-card p-3 print:hidden"
    >
      <div class="flex items-center gap-3">
        <BackButton
          label="Detail Surat"
          @click="() => void router.push(`/letters/${letterId}`)"
        />
        <span class="text-sm font-medium">
          {{ letter?.letterNumber ?? letter?.subject ?? 'Pratinjau Cetak' }}
        </span>
      </div>

      <Button
        v-if="letter"
        type="button"
        data-testid="trigger-print-button"
        @click="triggerPrint"
      >
        <Printer aria-hidden="true" />
        Cetak / Simpan PDF
      </Button>
    </div>

    <Alert
      v-if="isError"
      variant="destructive"
      role="alert"
      class="print:hidden"
    >
      <AlertTitle>Gagal memuat surat untuk dicetak</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Data surat tidak ditemukan atau gagal diambil.</span>
        <Button
          type="button"
          variant="outline"
          @click="() => void refetch()"
        >
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <Skeleton
      v-else-if="isPending"
      class="mx-auto h-96 w-full max-w-[210mm] rounded-lg print:hidden"
    />

    <CounselingLetterPrintDocument
      v-else-if="letter"
      :letter="letter"
    />
  </div>
</template>
