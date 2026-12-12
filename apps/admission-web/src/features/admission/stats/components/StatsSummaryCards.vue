<script setup lang="ts">
import { ArrowRight } from '@lucide/vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { RouterLink } from 'vue-router'

defineProps<{
  total: number
  needsAction: number
  accepted: number
  enrolled: number
  scopeLabel: string
}>()
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Total Pendaftar</CardTitle>
      </CardHeader>
      <CardContent class="p-4">
        <p class="text-2xl font-semibold">{{ total }}</p>
        <p class="text-xs text-muted-foreground">{{ scopeLabel }}</p>
      </CardContent>
    </Card>

    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Perlu Tindakan</CardTitle>
      </CardHeader>
      <CardContent class="space-y-1 p-4">
        <p class="text-2xl font-semibold text-warning">{{ needsAction }}</p>
        <RouterLink
          to="/admin/applicants?status=SUBMITTED"
          class="inline-flex items-center gap-1 text-xs text-primary hover:underline"
        >
          Lihat antrean
          <ArrowRight class="size-3" />
        </RouterLink>
      </CardContent>
    </Card>

    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Diterima</CardTitle>
      </CardHeader>
      <CardContent class="p-4">
        <p class="text-2xl font-semibold">{{ accepted }}</p>
        <p class="text-xs text-muted-foreground">Menunggu daftar ulang</p>
      </CardContent>
    </Card>

    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Resmi Terdaftar</CardTitle>
      </CardHeader>
      <CardContent class="p-4">
        <p class="text-2xl font-semibold">{{ enrolled }}</p>
        <p class="text-xs text-muted-foreground">Sudah menjadi santri</p>
      </CardContent>
    </Card>
  </div>
</template>
