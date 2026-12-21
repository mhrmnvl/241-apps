<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Plus } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import EventWorkspacePage from '../components/EventWorkspacePage.vue'
import RoomFormDialog from '../components/RoomFormDialog.vue'
import { buildRoomColumns } from '../components/roomColumns'
import { useEventWorkspace } from '../composables/useEventWorkspace'
import { examEventService } from '../services/examEventService'
import type { ExamRoom, UserOption } from '../types'

const router = useRouter()
const { hasPermission } = useAuthSession()
const workspace = useEventWorkspace()
const {
  events,
  event,
  visibleRooms,
  loading,
  loadFailed,
  canManage,
  load,
  select,
} = workspace

const technicians = ref<UserOption[]>([])
const roomOpen = ref(false)
const editingRoom = ref<ExamRoom | null>(null)

const technicianName = (userId: string | null) =>
  technicians.value.find((person) => person.id === userId)?.identifier ??
  'Belum ditugaskan'

const columns = computed(() =>
  buildRoomColumns({
    canManage: canManage.value,
    technicianName,
    onEdit: (room) => {
      editingRoom.value = room
      roomOpen.value = true
    },
  }),
)

function openCreateRoom() {
  editingRoom.value = null
  roomOpen.value = true
}

useBreadcrumbs(() => [
  { title: 'Ujian', href: '#' },
  { title: 'Persiapan', href: '#' },
  { title: 'Ruangan', href: '/exam/room-setup' },
  ...(event.value ? [{ title: event.value.name }] : []),
])

onMounted(async () => {
  technicians.value = hasPermission('users.read')
    ? await examEventService.loadStaff('EXAM_TECHNICIAN', true)
    : []
})
</script>

<template>
  <EventWorkspacePage
    :title="event?.name ?? 'Ruangan'"
    back-label="Kembali ke Ruangan"
    hide-event-meta
    :events="events"
    :event="event"
    :loading="loading"
    :load-failed="loadFailed"
    @select="select"
    @retry="load()"
    @back="router.push('/exam/room-setup')"
  >
    <template #actions>
      <Button
        v-if="canManage && event"
        @click="openCreateRoom"
      >
        <Plus class="size-4" />
        Tambah
      </Button>
    </template>

    <DataTable
      mobile="cards"
      hide-pagination
      :columns="columns"
      :data="visibleRooms"
      :is-loading="loading"
      item-label="ruangan"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada ruangan pada periode ini." />
      </template>
    </DataTable>

    <RoomFormDialog
      v-if="roomOpen && event"
      v-model:open="roomOpen"
      :event-id="event.id"
      :room="editingRoom"
      @saved="load()"
    />
  </EventWorkspacePage>
</template>
