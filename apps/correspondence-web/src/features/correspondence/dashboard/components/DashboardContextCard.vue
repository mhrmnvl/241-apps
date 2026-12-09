<script setup lang="ts">
import { AlertTriangle } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { LookupContext } from '../types'

defineProps<{
  context: LookupContext | undefined
  logoUrl: string | null
}>()
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
    data-testid="dashboard-context-card"
  >
    <CardHeader standard>
      <CardTitle size="md">Konteks Madrasah</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <div class="flex items-center gap-3">
        <img
          :src="logoUrl ?? '/logo.webp'"
          alt="Logo madrasah"
          class="size-12 shrink-0 rounded-md border border-border bg-background object-contain p-1"
        />
        <div class="min-w-0 space-y-1">
          <p class="truncate text-md font-semibold text-foreground">
            {{ context?.schoolProfile?.name ?? 'MTs Persis 241 Al-Ikhlash' }}
          </p>
          <p class="text-control text-muted-foreground">
            Tahun Ajaran Aktif:
            <span class="font-medium text-foreground">
              {{ context?.activeAcademicYearName ?? 'Belum tersedia' }}
            </span>
          </p>
        </div>
      </div>

      <Alert
        v-if="context?.degraded"
        data-testid="context-degraded-alert"
        class="border-warning/30 bg-warning/10 text-warning"
      >
        <AlertTriangle class="size-4" />
        <AlertTitle>Mode konteks terbatas</AlertTitle>
        <AlertDescription>
          Sebagian informasi tahun ajaran atau profil madrasah sedang dalam mode
          terbatas.
        </AlertDescription>
      </Alert>

      <dl
        class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
      >
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">NPSN</dt>
          <dd class="text-control font-medium text-foreground tabular-nums">
            {{ context?.schoolProfile?.npsn ?? '-' }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">NSM</dt>
          <dd class="text-control font-medium text-foreground tabular-nums">
            {{ context?.schoolProfile?.nsm ?? '-' }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Telepon</dt>
          <dd class="text-control font-medium text-foreground">
            {{ context?.schoolProfile?.phone ?? '-' }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Email</dt>
          <dd class="text-control font-medium text-foreground">
            {{ context?.schoolProfile?.email ?? '-' }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Alamat</dt>
          <dd class="text-control font-medium text-foreground">
            {{ context?.schoolProfile?.address ?? '-' }}
          </dd>
        </div>
      </dl>
    </CardContent>
  </Card>
</template>
