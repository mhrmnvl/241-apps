<script setup lang="ts">
import { computed } from 'vue'
import { Maximize2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { SchoolUnitAddress } from '../types'
import { formatCoordinate, formatValue, hasCoordinates } from '../utils'
import SchoolLocationMap from './SchoolLocationMap.vue'

const props = defineProps<{
  address: SchoolUnitAddress
  mapTitle: string
}>()

const emit = defineEmits<{
  openMap: []
}>()

const hasPin = computed(() => hasCoordinates(props.address))

const hasValidAddress = computed(() => {
  const a = props.address
  return Boolean(
    a.street || a.village || a.district || a.city || a.province || a.postalCode,
  )
})

const rows = computed(() => {
  const a = props.address
  return [
    ['Jalan / Gedung', a.street],
    ['RT / RW', a.rt || a.rw ? `${a.rt || '-'} / ${a.rw || '-'}` : ''],
    ['Kelurahan / Desa', a.village],
    ['Kecamatan', a.district],
    ['Kota / Kabupaten', a.city],
    ['Provinsi', a.province],
    ['Negara', a.country],
    ['Kode Pos', a.postalCode],
  ]
})
</script>

<template>
  <div class="grid gap-4 lg:grid-cols-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Alamat Lembaga</CardTitle>
      </CardHeader>
      <CardContent variant="standard">
        <dl
          v-if="hasValidAddress"
          class="grid gap-x-6 gap-y-3 sm:grid-cols-2"
        >
          <div
            v-for="[label, value] in rows"
            :key="label"
            class="flex min-w-0 flex-col gap-0.5"
          >
            <dt class="text-muted-foreground">{{ label }}</dt>
            <dd class="font-medium wrap-break-word">
              {{ formatValue(value) }}
            </dd>
          </div>
        </dl>
        <p
          v-else
          class="py-8 text-center text-muted-foreground"
        >
          Alamat lembaga belum diisi.
        </p>
      </CardContent>
    </Card>

    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="md">Peta Lokasi</CardTitle>
        <Button
          type="button"
          variant="outline"
          size="sm"
          @click="emit('openMap')"
        >
          <Maximize2 class="size-4" />
          Perbesar
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="space-y-4"
      >
        <div
          v-if="hasPin"
          class="h-[220px] w-full overflow-hidden rounded-md border"
        >
          <SchoolLocationMap
            :latitude="address.latitude ?? 0"
            :longitude="address.longitude ?? 0"
            :interactive="false"
            :title="mapTitle"
          />
        </div>
        <p
          v-else
          class="py-8 text-center text-muted-foreground"
        >
          Titik koordinat lokasi belum diatur.
        </p>

        <dl class="grid grid-cols-2 gap-x-6 gap-y-3">
          <div class="flex flex-col gap-0.5">
            <dt class="text-muted-foreground">Latitude</dt>
            <dd class="font-medium tabular-nums">
              {{ formatCoordinate(address.latitude) }}
            </dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-muted-foreground">Longitude</dt>
            <dd class="font-medium tabular-nums">
              {{ formatCoordinate(address.longitude) }}
            </dd>
          </div>
        </dl>
      </CardContent>
    </Card>
  </div>
</template>
