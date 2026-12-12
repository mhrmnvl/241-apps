<script setup lang="ts">
import { computed } from 'vue'
import { Building2, ExternalLink } from '@lucide/vue'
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

const typeLabel = computed(() => props.schoolUnit.type?.name ?? '-')

const websiteHref = computed(() => {
  const site = props.schoolUnit.website.trim()
  if (!site) return ''
  return site.startsWith('http') ? site : `https://${site}`
})
</script>

<template>
  <Card
    gap="none"
    class="shadow-xs"
  >
    <CardHeader standard>
      <div class="flex items-center gap-3">
        <Building2 class="size-4 text-primary shrink-0" />
        <CardTitle size="md">Identitas, Legalitas &amp; Kontak</CardTitle>
      </div>
    </CardHeader>

    <CardContent variant="standard">
      <dl class="grid grid-cols-1 gap-x-6 gap-y-4 text-sm sm:grid-cols-2">
        <div>
          <dt class="text-xs font-medium text-muted-foreground">Nama Resmi</dt>
          <dd class="font-semibold text-foreground mt-0.5">
            {{ formatValue(schoolUnit.name) }}
          </dd>
        </div>

        <div>
          <dt class="text-xs font-medium text-muted-foreground">Nama Alias</dt>
          <dd class="font-semibold text-foreground mt-0.5">
            {{ formatValue(schoolUnit.surname) }}
          </dd>
        </div>

        <div>
          <dt class="text-xs font-medium text-muted-foreground">
            Nomor Pokok Sekolah Nasional (NPSN)
          </dt>
          <dd class="font-semibold text-foreground mt-0.5">
            {{ formatValue(schoolUnit.npsn) }}
          </dd>
        </div>

        <div>
          <dt class="text-xs font-medium text-muted-foreground">
            Nomor Statistik Madrasah (NSM)
          </dt>
          <dd class="font-semibold text-foreground mt-0.5">
            {{ formatValue(schoolUnit.nsm) }}
          </dd>
        </div>

        <div>
          <dt class="text-xs font-medium text-muted-foreground">Status</dt>
          <dd class="font-semibold text-foreground mt-0.5">
            {{ formatValue(statusLabel) }}
          </dd>
        </div>

        <div>
          <dt class="text-xs font-medium text-muted-foreground">Jenjang</dt>
          <dd class="font-semibold text-foreground mt-0.5">
            {{ formatValue(typeLabel) }}
          </dd>
        </div>

        <div>
          <dt class="text-xs font-medium text-muted-foreground">
            Nomor Pokok Wajib Pajak (NPWP)
          </dt>
          <dd class="font-semibold text-foreground mt-0.5">
            {{ formatValue(schoolUnit.npwp) }}
          </dd>
        </div>

        <div>
          <dt class="text-xs font-medium text-muted-foreground">
            Nomor Telepon
          </dt>
          <dd class="font-semibold text-foreground mt-0.5">
            {{ formatValue(schoolUnit.phone) }}
          </dd>
        </div>

        <div>
          <dt class="text-xs font-medium text-muted-foreground">Email Resmi</dt>
          <dd class="font-semibold text-foreground mt-0.5">
            {{ formatValue(schoolUnit.email) }}
          </dd>
        </div>

        <div>
          <dt class="text-xs font-medium text-muted-foreground">
            Situs Web Resmi
          </dt>
          <dd class="mt-0.5">
            <a
              v-if="websiteHref"
              :href="websiteHref"
              target="_blank"
              rel="noreferrer"
              class="inline-flex items-center gap-1.5 font-medium text-primary hover:underline break-all"
            >
              {{ schoolUnit.website }}
              <ExternalLink class="size-3 shrink-0 opacity-70" />
            </a>
            <span
              v-else
              class="font-semibold text-foreground"
              >-</span
            >
          </dd>
        </div>
      </dl>
    </CardContent>
  </Card>
</template>
