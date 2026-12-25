<script setup lang="ts">
import { FileText } from '@lucide/vue'
import { computed } from 'vue'
import type { DocumentTypeSummaryDto } from '../../shared/types'
import { useInView } from '../composables/useInView'

const props = defineProps<{
  documentTypes: DocumentTypeSummaryDto[]
  loading: boolean
}>()

const REQUIREMENT_RANK: Record<string, number> = {
  REQUIRED: 0,
  LATER: 1,
  OPTIONAL: 2,
}

const sortedDocumentTypes = computed(() =>
  [...props.documentTypes].sort(
    (a, b) =>
      (REQUIREMENT_RANK[a.requirement] ?? 3) -
      (REQUIREMENT_RANK[b.requirement] ?? 3),
  ),
)

const { target, visible } = useInView()
</script>

<template>
  <section
    :ref="target"
    class="scroll-mt-14 bg-white py-14 sm:py-20"
    aria-labelledby="requirements-title"
  >
    <div
      class="mx-auto grid max-w-7xl gap-6 px-4 sm:px-6 lg:grid-cols-[0.85fr_1.15fr] lg:gap-12 lg:px-8"
    >
      <div class="space-y-4">
        <h2
          id="requirements-title"
          class="font-[Georgia,serif] text-4xl leading-[1.1] font-normal tracking-tight text-[#203f73] sm:text-5xl"
        >
          Persyaratan berkas
        </h2>
        <p class="text-sm leading-7 text-slate-700">
          Siapkan dokumen berikut sebelum mengirim formulir pendaftaran. Berkas
          susulan dapat dilengkapi setelah dinyatakan diterima.
        </p>
        <div
          class="rounded-2xl border border-[#203f73]/15 bg-[#f5f2e9] p-4 text-xs leading-6 text-slate-700"
        >
          <p class="font-semibold text-[#203f73]">Tips menyiapkan berkas</p>
          <p class="mt-1">
            Foto atau pindai berkasmu sampai tulisannya terbaca jelas, lalu
            simpan sebagai JPG, PNG, atau PDF dengan ukuran di bawah 10 MB.
            Tenang, kalau ada yang perlu diperbaiki, panitia akan memberi tahu
            lewat akunmu.
          </p>
        </div>
      </div>

      <div
        v-if="loading"
        role="status"
        class="space-y-3 border-t border-[#203f73]/25 pt-4"
      >
        <p class="text-sm text-slate-600">Memuat daftar berkas...</p>
        <div
          v-for="skeleton in 4"
          :key="skeleton"
          class="h-12 animate-pulse rounded-lg bg-slate-200"
        />
      </div>

      <ul
        v-else-if="sortedDocumentTypes.length"
        class="grid content-start gap-3 sm:grid-cols-2"
      >
        <li
          v-for="(documentType, index) in sortedDocumentTypes"
          :key="documentType.id"
          class="flex items-center gap-4 rounded-2xl bg-[#f5f2e9] px-4 py-4 transition duration-500 ease-out"
          :class="
            visible ? 'translate-y-0 opacity-100' : 'translate-y-4 opacity-0'
          "
          :style="{ transitionDelay: `${Math.min(index, 8) * 70}ms` }"
        >
          <span
            class="grid size-10 shrink-0 place-items-center rounded-full bg-white text-[#203f73]"
          >
            <FileText
              class="size-5"
              aria-hidden="true"
            />
          </span>
          <div class="min-w-0 flex-1">
            <p class="text-sm font-semibold text-[#203f73]">
              {{ documentType.name }}
            </p>
            <p class="text-xs text-slate-600">
              {{
                documentType.requirement === 'REQUIRED'
                  ? 'Wajib saat pendaftaran'
                  : documentType.requirement === 'LATER'
                    ? 'Berkas susulan'
                    : 'Opsional'
              }}
            </p>
          </div>
        </li>
      </ul>

      <div
        v-else
        class="border-t border-[#203f73]/25 py-8 text-sm leading-6 text-slate-700"
      >
        Daftar berkas belum tersedia. Silakan cek kembali nanti.
      </div>
    </div>
  </section>
</template>
