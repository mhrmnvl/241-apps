<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useSeatAssignment } from '../composables/useSeatAssignment'
import {
  examEventService,
  type SeatedStudent,
} from '../services/examEventService'
import type { ExamRoom } from '../types'
import AllowLateDialog from './AllowLateDialog.vue'
import SeatGenerateDialog from './SeatGenerateDialog.vue'
import { buildSeatColumns } from './seatColumns'
import UnseatedStudentsCard from './UnseatedStudentsCard.vue'

const props = defineProps<{
  rooms: ExamRoom[]
  semesterId: string
  canSupervise: boolean
  canAssign: boolean
  canActOnRoom: (room: ExamRoom) => boolean
}>()

const seat = useSeatAssignment(
  () => props.rooms,
  () => props.semesterId,
)

const picked = ref<Set<string>>(new Set())
const generateOpen = ref(false)
const eventId = computed(() => props.rooms[0]?.eventId ?? '')
const flagTarget = ref<SeatedStudent | null>(null)
const flagReason = ref('')
const flagSaving = ref(false)
const flagError = ref<string | null>(null)

const selectedRoom = computed(
  () => props.rooms.find((room) => room.id === seat.roomId.value) ?? null,
)
const canPickRoom = computed(
  () => props.canSupervise || props.rooms.some(props.canActOnRoom),
)

const columns = buildSeatColumns({
  canFlag: () =>
    selectedRoom.value !== null && props.canActOnRoom(selectedRoom.value),
  onFlag: (row) => {
    flagTarget.value = row
    flagReason.value = ''
    flagError.value = null
  },
})

async function submitFlag() {
  const row = flagTarget.value
  if (!row || flagReason.value.trim().length < 5) return
  flagSaving.value = true
  const result = await examEventService.allowLate(
    seat.roomId.value,
    row.studentId,
    flagReason.value.trim(),
  )
  flagSaving.value = false
  if (result.success) {
    flagTarget.value = null
    await seat.load()
  } else {
    flagError.value = result.error
  }
}

function toggle(studentId: string) {
  const next = new Set(picked.value)
  if (next.has(studentId)) next.delete(studentId)
  else next.add(studentId)
  picked.value = next
}

async function assignPicked() {
  const chosen = seat.available.value.filter((row) =>
    picked.value.has(row.studentId),
  )
  let number = seat.nextSeatNumber.value
  const payload = chosen.map((row) => ({
    studentId: row.studentId,
    classroomId: row.classroomId,
    seatNumber: number++,
  }))
  const done = await seat.assign(payload)
  if (done) picked.value = new Set()
}

onMounted(() => {
  const first = props.canSupervise
    ? props.rooms[0]
    : props.rooms.find(props.canActOnRoom)
  if (first) void seat.load(first.id)
})
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-end gap-3">
      <FloatingLabelField
        v-if="canPickRoom"
        label="Ruangan"
        :for="'seat-room'"
        class="w-fit min-w-48"
        floating
      >
        <Select
          :model-value="seat.roomId.value"
          @update:model-value="seat.load(String($event))"
        >
          <SelectTrigger
            id="seat-room"
            class="w-full"
          >
            <SelectValue placeholder="Pilih ruangan" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="room in rooms"
              :key="room.id"
              :value="room.id"
            >
              {{ room.code }} · {{ room.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>
      <p
        v-if="selectedRoom"
        class="text-control text-muted-foreground"
      >
        {{ seat.seats.value.length }} dari {{ selectedRoom.capacity }} kursi
        terisi
      </p>
    </div>

    <div
      v-if="seat.error.value"
      class="space-y-3 rounded-md border p-3 text-control"
      role="alert"
    >
      <p>{{ seat.error.value }}</p>
      <Button
        variant="outline"
        @click="seat.load()"
      >
        Coba lagi
      </Button>
    </div>

    <DataTable
      v-else
      mobile="cards"
      hide-pagination
      :columns="columns"
      :data="seat.seats.value"
      :is-loading="seat.loading.value"
      item-label="kursi"
    >
      <template #empty>
        <DataTableEmpty
          :message="
            seat.roomId.value
              ? 'Belum ada siswa yang duduk di ruangan ini.'
              : 'Pilih ruangan untuk melihat kursi.'
          "
        />
      </template>
    </DataTable>

    <div
      v-if="canAssign && rooms.length > 0"
      class="flex flex-wrap items-center justify-end gap-3 rounded-md border p-4"
    >
      <Button
        :disabled="seat.saving.value"
        @click="generateOpen = true"
      >
        Generate Kursi
      </Button>
    </div>

    <SeatGenerateDialog
      :open="generateOpen"
      :event-id="eventId"
      :students="seat.candidates.value"
      @update:open="generateOpen = $event"
      @saved="seat.load()"
    />

    <UnseatedStudentsCard
      v-if="canAssign && seat.roomId.value"
      :available="seat.available.value"
      :picked="picked"
      :saving="seat.saving.value"
      @toggle="toggle"
      @assign="assignPicked"
    />

    <AllowLateDialog
      v-model:reason="flagReason"
      :target="flagTarget"
      :saving="flagSaving"
      :error="flagError"
      @close="flagTarget = null"
      @submit="submitFlag"
    />
  </div>
</template>
