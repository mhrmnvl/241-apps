<script setup lang="ts">
import { computed } from 'vue'
import { MapPin, MapPinned, Maximize2 } from '@lucide/vue'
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

const rtRwText = computed(() =>
  props.address.rt || props.address.rw
    ? `${props.address.rt || '-'} / ${props.address.rw || '-'}`
    : '-',
)
</script>

<template>
  <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
    <Card
      gap="none"
      class="shadow-xs"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <MapPin class="size-4 text-primary shrink-0" />
          <CardTitle size="md">Alamat Lembaga</CardTitle>
        </div>
      </CardHeader>

      <CardContent variant="standard">
        <dl
          v-if="hasValidAddress"
          class="grid grid-cols-2 gap-x-6 gap-y-4 text-sm"
        >
          <div>
            <dt class="text-xs font-medium text-muted-foreground">
              Jalan / Gedung
            </dt>
            <dd class="font-medium text-foreground mt-0.5">
              {{ formatValue(address.street) }}
            </dd>
          </div>

          <div>
            <dt class="text-xs font-medium text-muted-foreground">RT / RW</dt>
            <dd class="font-medium text-foreground mt-0.5">
              {{ rtRwText }}
            </dd>
          </div>

          <div>
            <dt class="text-xs font-medium text-muted-foreground">
              Kelurahan / Desa
            </dt>
            <dd class="font-medium text-foreground mt-0.5">
              {{ formatValue(address.village) }}
            </dd>
          </div>

          <div>
            <dt class="text-xs font-medium text-muted-foreground">Kecamatan</dt>
            <dd class="font-medium text-foreground mt-0.5">
              {{ formatValue(address.district) }}
            </dd>
          </div>

          <div>
            <dt class="text-xs font-medium text-muted-foreground">
              Kota / Kabupaten
            </dt>
            <dd class="font-medium text-foreground mt-0.5">
              {{ formatValue(address.city) }}
            </dd>
          </div>

          <div>
            <dt class="text-xs font-medium text-muted-foreground">Provinsi</dt>
            <dd class="font-medium text-foreground mt-0.5">
              {{ formatValue(address.province) }}
            </dd>
          </div>

          <div>
            <dt class="text-xs font-medium text-muted-foreground">Negara</dt>
            <dd class="font-medium text-foreground mt-0.5">
              {{ formatValue(address.country) }}
            </dd>
          </div>

          <div>
            <dt class="text-xs font-medium text-muted-foreground">Kode Pos</dt>
            <dd class="font-medium text-foreground mt-0.5">
              {{ formatValue(address.postalCode) }}
            </dd>
          </div>
        </dl>

        <p
          v-else
          class="py-8 text-center text-sm text-muted-foreground"
        >
          Alamat lembaga belum diisi.
        </p>
      </CardContent>
    </Card>

    <Card
      gap="none"
      class="shadow-xs"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <MapPinned class="size-4 text-primary shrink-0" />
          <CardTitle size="md">Peta Lokasi</CardTitle>
        </div>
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
          class="h-[220px] w-full overflow-hidden rounded-xl border"
        >
          <SchoolLocationMap
            :latitude="address.latitude ?? 0"
            :longitude="address.longitude ?? 0"
            :interactive="false"
            :title="mapTitle"
          />
        </div>
        <div
          v-else
          class="flex h-[220px] flex-col items-center justify-center gap-2 rounded-xl border border-dashed text-center"
        >
          <MapPin class="size-6 text-muted-foreground" />
          <p class="text-sm text-muted-foreground">
            Titik koordinat lokasi belum diatur.
          </p>
        </div>

        <dl class="grid grid-cols-2 gap-4 text-sm">
          <div>
            <dt class="text-xs font-medium text-muted-foreground">Latitude</dt>
            <dd class="font-semibold text-foreground tabular-nums">
              {{ formatCoordinate(address.latitude) }}
            </dd>
          </div>
          <div>
            <dt class="text-xs font-medium text-muted-foreground">Longitude</dt>
            <dd class="font-semibold text-foreground tabular-nums">
              {{ formatCoordinate(address.longitude) }}
            </dd>
          </div>
        </dl>
      </CardContent>
    </Card>
  </div>
</template>
