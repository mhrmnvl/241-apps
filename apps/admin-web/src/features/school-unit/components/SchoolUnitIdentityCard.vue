<script setup lang="ts">
import { computed } from 'vue'
import { ExternalLink } from '@lucide/vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { STATUS_OPTIONS } from '../constants'
import type { SchoolUnitProfile } from '../types'
import { formatValue } from '../utils'

const props = defineProps<{
  schoolUnit: SchoolUnitProfile
}>()

const statusLabel = computed(
  () =>
    STATUS_OPTIONS.find((opt) => opt.value === props.schoolUnit.status)
      ?.label ?? props.schoolUnit.status,
)

const rows = computed(() => [
  ['Nama Resmi', props.schoolUnit.name],
  ['Nama Alias', props.schoolUnit.surname],
  ['Nomor Pokok Sekolah Nasional (NPSN)', props.schoolUnit.npsn],
  ['Nomor Statistik Madrasah (NSM)', props.schoolUnit.nsm],
  ['Status', statusLabel.value],
  ['Jenjang', props.schoolUnit.type?.name],
  ['Nomor Pokok Wajib Pajak (NPWP)', props.schoolUnit.npwp],
  ['Nomor Telepon', props.schoolUnit.phone],
  ['Email Resmi', props.schoolUnit.email],
])

const websiteHref = computed(() => {
  const site = props.schoolUnit.website.trim()
  if (!site) return ''
  return site.startsWith('http') ? site : `https://${site}`
})
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Identitas, Legalitas &amp; Kontak</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <dl class="grid gap-x-6 gap-y-3 sm:grid-cols-2 lg:grid-cols-3">
        <div
          v-for="[label, value] in rows"
          :key="label"
          class="flex min-w-0 flex-col gap-0.5"
        >
          <dt class="text-muted-foreground">{{ label }}</dt>
          <dd class="font-medium wrap-break-word">{{ formatValue(value) }}</dd>
        </div>
        <div class="flex min-w-0 flex-col gap-0.5">
          <dt class="text-muted-foreground">Situs Web Resmi</dt>
          <dd class="font-medium">
            <a
              v-if="websiteHref"
              :href="websiteHref"
              target="_blank"
              rel="noreferrer"
              class="inline-flex items-center gap-1.5 break-all text-primary hover:underline"
            >
              {{ schoolUnit.website }}
              <ExternalLink class="size-3 shrink-0" />
            </a>
            <template v-else>-</template>
          </dd>
        </div>
      </dl>
    </CardContent>
  </Card>
</template>
