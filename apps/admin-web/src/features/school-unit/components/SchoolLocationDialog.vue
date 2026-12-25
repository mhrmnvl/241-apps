<script setup lang="ts">
import { computed } from 'vue'
import { ExternalLink, MapPin, Navigation } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import type { SchoolUnitAddress } from '../types'
import { buildFullAddress, formatCoordinate, hasCoordinates } from '../utils'
import SchoolLocationMap from './SchoolLocationMap.vue'

const props = defineProps<{
  open: boolean
  address: SchoolUnitAddress
}>()

const emit = defineEmits<{ 'update:open': [value: boolean] }>()

const open = computed({
  get: () => props.open,
  set: (value: boolean) => emit('update:open', value),
})

const hasPin = computed(() => hasCoordinates(props.address))
const fullAddress = computed(() => buildFullAddress(props.address))

const googleMapsUrl = computed(() =>
  hasPin.value
    ? `https://www.google.com/maps/search/?api=1&query=${props.address.latitude},${props.address.longitude}`
    : '',
)

const openStreetMapUrl = computed(() =>
  hasPin.value
    ? `https://www.openstreetmap.org/?mlat=${props.address.latitude}&mlon=${props.address.longitude}#map=17/${props.address.latitude}/${props.address.longitude}`
    : '',
)
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Lokasi</DialogTitle>
        <DialogDescription>Lokasi sekolah pada peta.</DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div
          v-if="hasPin"
          class="h-[280px] w-full overflow-hidden rounded-md border"
        >
          <SchoolLocationMap
            :latitude="address.latitude ?? 0"
            :longitude="address.longitude ?? 0"
            :zoom="17"
          />
        </div>

        <div
          v-else
          class="flex h-[280px] w-full flex-col items-center justify-center gap-2 rounded-md border border-dashed text-center"
        >
          <MapPin class="size-8 text-muted-foreground" />
          <p class="text-sm font-medium text-foreground">
            Titik lokasi belum diatur
          </p>
          <p class="max-w-sm text-sm text-muted-foreground">
            Isi Latitude dan Longitude pada form Alamat untuk menampilkan peta
            di sini.
          </p>
        </div>

        <dl class="grid grid-cols-2 gap-x-6 gap-y-3">
          <div class="col-span-2 flex flex-col gap-0.5">
            <dt class="text-muted-foreground">Alamat</dt>
            <dd class="font-medium">
              {{ fullAddress }}
            </dd>
          </div>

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
      </DialogBody>

      <DialogFooter
        standard
        class="flex-wrap justify-between"
      >
        <Button
          type="button"
          variant="outline"
          @click="open = false"
        >
          Tutup
        </Button>
        <div
          v-if="hasPin"
          class="flex flex-wrap gap-2"
        >
          <Button
            as="a"
            :href="googleMapsUrl"
            target="_blank"
            rel="noreferrer"
          >
            <Navigation class="size-4" />
            Buka di Google Maps
          </Button>
          <Button
            as="a"
            :href="openStreetMapUrl"
            target="_blank"
            rel="noreferrer"
            variant="outline"
          >
            <ExternalLink class="size-4" />
            Buka di OpenStreetMap
          </Button>
        </div>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
