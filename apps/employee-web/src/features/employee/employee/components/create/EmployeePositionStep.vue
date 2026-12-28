<script setup lang="ts">
import { Plus, Trash2 } from '@lucide/vue'
import { DatePicker } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardHeader, CardTitle } from '@mts241alikhlash/ui/card'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { Position } from '../../../position/types'
import type { EmployeePositionInput } from '../../types'

defineProps<{
  extraPositions: EmployeePositionInput[]
  positions: Position[]
}>()

const emit = defineEmits<{
  addPosition: []
  removePosition: [index: number]
}>()
</script>

<template>
  <div class="flex flex-col">
    <div class="-mt-3 mb-2 flex items-center justify-end">
      <Button
        type="button"
        size="sm"
        variant="outline"
        class="gap-1.5 shadow-xs"
        @click="emit('addPosition')"
      >
        <Plus class="size-3.5" />
        Tambah Jabatan
      </Button>
    </div>

    <div class="max-h-[48vh] space-y-4 overflow-y-auto pr-1">
      <p
        v-if="extraPositions.length === 0"
        class="rounded-xl border border-dashed bg-muted/5 py-6 text-center text-sm italic text-muted-foreground"
      >
        Belum ada jabatan tambahan.
      </p>

      <template v-else>
        <Card
          v-for="(pos, index) in extraPositions"
          :key="index"
          gap="none"
          class="overflow-hidden border bg-card shadow-xs transition-all hover:border-primary/20"
        >
          <CardHeader standard>
            <CardTitle size="md">Jabatan {{ index + 1 }}</CardTitle>
            <Button
              type="button"
              size="icon"
              variant="ghost"
              class="rounded-lg text-muted-foreground transition-colors hover:bg-destructive-soft hover:text-destructive"
              aria-label="Hapus jabatan"
              @click="emit('removePosition', index)"
            >
              <Trash2 class="size-4" />
            </Button>
          </CardHeader>
          <div class="grid items-start gap-4 p-4 md:grid-cols-2">
            <div class="space-y-2">
              <label class="text-sm font-medium">Jabatan</label>
              <Select v-model="pos.positionId">
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih jabatan" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem
                    v-for="p in positions"
                    :key="p.id"
                    :value="p.id"
                  >
                    {{ p.name }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </div>
            <div class="space-y-2">
              <label class="text-sm font-medium">Tanggal Mulai</label>
              <DatePicker
                v-model="pos.hireDate"
                allow-future-dates
              />
            </div>
          </div>
        </Card>
      </template>
    </div>
  </div>
</template>
