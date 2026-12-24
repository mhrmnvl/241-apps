<script setup lang="ts">
import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, useId, watch } from 'vue'
import { Loader2, Trash2 } from '@lucide/vue'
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
import { toast } from 'vue-sonner'
import {
  studentEnrollmentApi,
  type Classroom,
  type ClassroomEnrollment,
} from '@/features/academic/classroom'
import { extracurricularApi } from '../api/extracurricularApi'
import type { Extracurricular } from '../types'
import ExtracurricularMemberPicker from './ExtracurricularMemberPicker.vue'

const props = defineProps<{
  item: Extracurricular | null
  semesterId: string
  classrooms: Classroom[]
  canReadEnrollments: boolean
}>()

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ saved: [] }>()

const id = useId()
const enrollments = ref<ClassroomEnrollment[]>([])
const memberIds = ref<Set<string>>(new Set())
const classroomId = ref('')
const picked = ref<Set<string>>(new Set())
const loading = ref(false)
const saving = ref(false)

const byId = computed(() => new Map(enrollments.value.map((e) => [e.id, e])))
const classroomCode = (cid: string) =>
  props.classrooms.find((c) => c.id === cid)?.code ?? '-'
const nameOf = (e: ClassroomEnrollment | undefined) =>
  e?.student?.user?.profile?.name ?? '-'

const members = computed(() =>
  [...memberIds.value]
    .map((eid) => byId.value.get(eid))
    .filter((e): e is ClassroomEnrollment => Boolean(e))
    .sort(
      (a, b) =>
        compareGrades(
          classroomCode(a.classroomId),
          classroomCode(b.classroomId),
        ) || nameOf(a).localeCompare(nameOf(b), 'id'),
    ),
)

const candidates = computed(() =>
  enrollments.value
    .filter(
      (e) => e.classroomId === classroomId.value && !memberIds.value.has(e.id),
    )
    .sort((a, b) => nameOf(a).localeCompare(nameOf(b), 'id')),
)

watch(
  open,
  async (isOpen) => {
    if (!isOpen || !props.item) return
    classroomId.value = ''
    picked.value = new Set()
    loading.value = true
    try {
      const [roster, enrolled] = await Promise.all([
        extracurricularApi.members(props.item.id, props.semesterId),
        props.canReadEnrollments
          ? studentEnrollmentApi.list({ semesterId: props.semesterId })
          : Promise.resolve([]),
      ])
      memberIds.value = new Set(roster)
      enrollments.value = enrolled
    } catch (err) {
      toast.error(readServiceError(err, 'Gagal memuat anggota.'))
    } finally {
      loading.value = false
    }
  },
  { immediate: true },
)

watch(classroomId, () => {
  picked.value = new Set()
})

function toggle(eid: string, checked: boolean) {
  const next = new Set(picked.value)
  if (checked) next.add(eid)
  else next.delete(eid)
  picked.value = next
}

function addPicked() {
  memberIds.value = new Set([...memberIds.value, ...picked.value])
  picked.value = new Set()
}

function removeMember(eid: string) {
  const next = new Set(memberIds.value)
  next.delete(eid)
  memberIds.value = next
}

async function save() {
  if (!props.item) return
  saving.value = true
  try {
    await extracurricularApi.saveMembers(props.item.id, props.semesterId, [
      ...memberIds.value,
    ])
    toast.success('Anggota disimpan.')
    emit('saved')
    open.value = false
  } catch (err) {
    toast.error(readServiceError(err, 'Gagal menyimpan anggota.'))
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="(value) => !saving && (open = value)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Anggota · {{ item?.name }}</DialogTitle>
        <DialogDescription>
          Anggota ekstrakurikuler semester ini.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <p
          v-if="loading"
          class="text-sm text-muted-foreground"
        >
          Memuat…
        </p>
        <template v-else>
          <ExtracurricularMemberPicker
            v-model:classroom-id="classroomId"
            :id-prefix="id"
            :classrooms="classrooms"
            :candidates="candidates"
            :picked="picked"
            @toggle="toggle"
            @add-picked="addPicked"
          />

          <section class="space-y-2">
            <h3 class="text-sm font-medium">Anggota ({{ members.length }})</h3>
            <p
              v-if="members.length === 0"
              class="text-sm text-muted-foreground"
            >
              Belum ada anggota.
            </p>
            <ul
              v-else
              class="max-h-72 divide-y overflow-y-auto rounded-md border"
            >
              <li
                v-for="e in members"
                :key="e.id"
                class="flex items-center justify-between gap-2 px-4 py-1.5 text-sm"
              >
                <span>
                  {{ nameOf(e) }}
                  <span class="text-muted-foreground">
                    · {{ classroomCode(e.classroomId) }}
                  </span>
                </span>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  :aria-label="`Keluarkan ${nameOf(e)}`"
                  @click="removeMember(e.id)"
                >
                  <Trash2 class="size-4" />
                </Button>
              </li>
            </ul>
          </section>
        </template>
      </DialogBody>

      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="saving"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          :disabled="saving || loading"
          @click="save"
        >
          <Loader2
            v-if="saving"
            class="size-4 animate-spin"
          />
          Simpan
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
