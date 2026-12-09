<script setup lang="ts">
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
import type { SchoolProfileRef } from '@/features/counseling/references/types'
import type { Incident, IncidentDetail } from '../types'
import TardinessEntrySlip from './TardinessEntrySlip.vue'

defineProps<{
  open: boolean
  incident: Incident | IncidentDetail | null
  schoolProfile?: SchoolProfileRef | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-tardiness-slip-dialog
    >
      <DialogHeader
        standard
        class="print:hidden"
      >
        <DialogTitle>Slip Izin Masuk Kelas</DialogTitle>
        <DialogDescription>
          Cetak atau simpan slip izin masuk kelas untuk santri terlambat.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <TardinessEntrySlip
          v-if="incident"
          :incident="incident"
          :school-profile="schoolProfile"
        />
      </DialogBody>
      <DialogFooter
        standard
        class="justify-end print:hidden"
      >
        <Button
          type="button"
          variant="outline"
          @click="emit('update:open', false)"
        >
          Tutup
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
