<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { Loader2 } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { SearchInput, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { loadFailure } from '@/shared/api/loadFailure'
import {
  cocurricularTeacherApi,
  type TeacherOption,
} from '../api/cocurricularTeacherApi'
import { cocurricularQueryKeys } from '../queryKeys'

const props = defineProps<{
  classroomId: string
  classroomCode: string
  semesterId: string
}>()

const open = defineModel<boolean>('open', { required: true })

const queryClient = useQueryClient()
const search = ref('')
const edited = ref<Set<string> | null>(null)

const assignedKey = computed(() =>
  cocurricularQueryKeys.teachers(props.classroomId, props.semesterId),
)
const candidatesQuery = useQuery({
  queryKey: cocurricularQueryKeys.teacherCandidates,
  queryFn: cocurricularTeacherApi.candidates,
  enabled: open,
})
const assignedQuery = useQuery({
  queryKey: assignedKey,
  queryFn: () =>
    cocurricularTeacherApi.assigned(props.classroomId, props.semesterId),
  enabled: open,
})
const failure = loadFailure(candidatesQuery, assignedQuery)

const assigned = computed(() => new Set(assignedQuery.data.value))
const selected = computed(() => edited.value ?? assigned.value)
const ready = computed(
  () =>
    candidatesQuery.data.value !== undefined &&
    assignedQuery.data.value !== undefined,
)

const nameOf = (teacher: TeacherOption) =>
  teacher.name ?? teacher.username ?? teacher.nip ?? '-'

const teachers = computed(() => {
  const term = search.value.trim().toLowerCase()
  return (candidatesQuery.data.value ?? [])
    .filter((teacher) => teacher.isActive || assigned.value.has(teacher.id))
    .filter((teacher) => nameOf(teacher).toLowerCase().includes(term))
    .sort((a, b) => nameOf(a).localeCompare(nameOf(b), 'id'))
})

watch([open, () => props.classroomId, () => props.semesterId], () => {
  search.value = ''
  edited.value = null
})

function toggle(id: string, checked: boolean) {
  const next = new Set(selected.value)
  if (checked) next.add(id)
  else next.delete(id)
  edited.value = next
}

const saveMutation = useMutation({
  mutationFn: () =>
    cocurricularTeacherApi.save(props.classroomId, props.semesterId, [
      ...selected.value,
    ]),
  onSuccess: (saved) => {
    queryClient.setQueryData(assignedKey.value, saved)
    toast.success('Guru kokurikuler disimpan.')
    open.value = false
  },
  onError: (error: unknown) => {
    toast.error(readServiceError(error, 'Gagal menyimpan guru kokurikuler.'))
  },
})
</script>

<template>
  <Dialog
    v-model:open="open"
    :busy="saveMutation.isPending.value"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Guru Kokurikuler · Kelas {{ classroomCode }}</DialogTitle>
        <DialogDescription>
          Guru yang dipilih dapat mengisi nilai kokurikuler kelas ini.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <ServiceUnavailable
          v-if="failure.isLoadingError.value"
          subject="Daftar guru"
          message="Terjadi gangguan saat mengambil daftar guru."
          :retry="failure.refetch"
          :is-retrying="failure.isFetching.value"
        />
        <Skeleton
          v-else-if="!ready"
          class="h-48 w-full"
        />
        <template v-else>
          <SearchInput
            v-model="search"
            label="Cari guru"
            class="sm:w-full"
          />
          <div class="max-h-72 space-y-1 overflow-y-auto rounded-md border p-2">
            <label
              v-for="teacher in teachers"
              :key="teacher.id"
              class="flex items-center gap-2"
            >
              <Checkbox
                :model-value="selected.has(teacher.id)"
                @update:model-value="(v) => toggle(teacher.id, v === true)"
              />
              {{ nameOf(teacher) }}{{ teacher.isActive ? '' : ' (Nonaktif)' }}
            </label>
            <p
              v-if="teachers.length === 0"
              class="text-muted-foreground"
            >
              Guru tidak ditemukan.
            </p>
          </div>
        </template>
      </DialogBody>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="saveMutation.isPending.value"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="button"
          data-testid="save-teachers"
          :disabled="!ready || saveMutation.isPending.value"
          @click="saveMutation.mutate()"
        >
          <Loader2
            v-if="saveMutation.isPending.value"
            class="animate-spin"
          />
          Simpan
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
