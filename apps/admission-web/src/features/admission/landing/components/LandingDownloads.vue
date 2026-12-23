<script setup lang="ts">
import { formatBytes } from '@mts241alikhlash/web-shared/utils/format'
import { Download, FileText } from '@lucide/vue'
import { publicApiUrl } from '@/shared/api/clients'
import type { ActiveDownloadDto } from '../types'

defineProps<{ downloads: ActiveDownloadDto[] }>()

function downloadHref(id: string): string {
  return publicApiUrl(`/admissions/downloads/${id}/file`)
}
</script>

<template>
  <section
    v-if="downloads.length > 0"
    id="unduhan"
    aria-labelledby="unduhan-title"
    class="scroll-mt-14 bg-[#f5f2e9] py-14 sm:py-20"
  >
    <div class="mx-auto w-full max-w-7xl px-4 sm:px-6 lg:px-8">
      <h2
        id="unduhan-title"
        class="font-[Georgia,serif] text-4xl leading-[1.1] font-normal tracking-tight text-[#203f73] sm:text-5xl"
      >
        Unduhan
      </h2>
      <p class="mt-4 max-w-xl text-sm leading-7 text-slate-700">
        Brosur dan formulir pendaftaran yang bisa kamu unduh, cetak, lalu bawa
        ke sekolah.
      </p>
      <ul class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <li
          v-for="item in downloads"
          :key="item.id"
          class="flex flex-col justify-between rounded-2xl bg-white p-6 shadow-sm ring-1 ring-black/5"
        >
          <div class="flex items-start gap-3">
            <FileText
              class="mt-0.5 size-6 shrink-0 text-[#836d29]"
              aria-hidden="true"
            />
            <div class="min-w-0">
              <h3 class="break-words font-semibold text-[#203f73]">
                {{ item.title }}
              </h3>
              <p
                v-if="item.description"
                class="mt-1 break-words text-sm leading-6 text-slate-700"
              >
                {{ item.description }}
              </p>
              <p class="mt-2 text-xs text-slate-600">
                PDF · {{ formatBytes(item.sizeBytes) }}
              </p>
            </div>
          </div>
          <a
            :href="downloadHref(item.id)"
            download
            rel="noopener"
            class="mt-6 inline-flex min-h-11 items-center justify-center gap-2 rounded-lg bg-[#203f73] px-4 text-sm font-semibold text-white hover:bg-[#1a335c] sm:self-start"
          >
            <Download
              class="size-4"
              aria-hidden="true"
            />
            Unduh <span class="sr-only">{{ item.title }}</span>
          </a>
        </li>
      </ul>
    </div>
  </section>
</template>
