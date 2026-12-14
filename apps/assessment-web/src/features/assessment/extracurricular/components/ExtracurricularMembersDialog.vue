<script setup lang="ts">
import { toRef, useId } from 'vue'
import { AlertCircle, Loader2, Trash2 } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useExtracurricularMembers } from '../composables/useExtracurricularMembers'

const props = defineProps<{
  item: { id: string; name: string } | null
  semesterId: string
}>()
const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ saved: [] }>()

const id = useId()
const {
  canReadEnrollments,
  classroomId,
  classrooms,
  candidates,
  members,
  picked,
  loading,
  saving,
  loadError,
  classroomCode,
  nameOf,
  toggle,
  addPicked,
  removeMember,
  save,
} = useExtracurricularMembers({
  open,
  item: toRef(props, 'item'),
  semesterId: toRef(props, 'semesterId'),
  onSaved: () => emit('saved'),
})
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
        <Alert
          v-if="!canReadEnrollments"
          variant="destructive"
        >
          <AlertCircle class="size-4" />
          <AlertDescription>
            Izin enrollments.read belum tersedia pada akun Anda untuk memuat
            daftar siswa semester ini.
          </AlertDescription>
        </Alert>
        <Alert
          v-else-if="loadError"
          variant="destructive"
        >
          <AlertCircle class="size-4" />
          <AlertDescription>{{ loadError }}</AlertDescription>
        </Alert>
        <p
          v-else-if="loading"
          class="text-muted-foreground"
        >
          Memuat…
        </p>
        <template v-else>
          <section class="space-y-2">
            <h3 class="text-md font-medium">Tambah dari kelas</h3>
            <FloatingLabelField
              label="Kelas"
              :for="`${id}-classroom`"
              class="w-fit min-w-36"
              floating
            >
              <Select v-model="classroomId">
                <SelectTrigger
                  :id="`${id}-classroom`"
                  class="w-full"
                >
                  <SelectValue placeholder="Pilih kelas" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem
                    v-for="c in classrooms"
                    :key="c.id"
                    :value="c.id"
                  >
                    {{ c.code }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </FloatingLabelField>
            <div
              v-if="candidates.length > 0"
              class="space-y-2"
            >
              <div
                class="max-h-48 space-y-1 overflow-y-auto rounded-md border p-2"
              >
                <label
                  v-for="e in candidates"
                  :key="e.id"
                  class="flex items-center gap-2"
                >
                  <Checkbox
                    :model-value="picked.has(e.id)"
                    @update:model-value="(v) => toggle(e.id, v === true)"
                  />
                  {{ nameOf(e) }}
                  <span class="text-muted-foreground">{{
                    e.student?.nis
                  }}</span>
                </label>
              </div>
              <Button
                variant="outline"
                :disabled="picked.size === 0"
                @click="addPicked"
              >
                Tambah {{ picked.size || '' }} siswa
              </Button>
            </div>
            <p
              v-else-if="classroomId"
              class="text-muted-foreground"
            >
              Semua siswa kelas ini sudah menjadi anggota.
            </p>
          </section>

          <section class="space-y-2">
            <h3 class="text-md font-medium">Anggota ({{ members.length }})</h3>
            <p
              v-if="members.length === 0"
              class="text-muted-foreground"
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
                class="flex items-center justify-between gap-2 px-4 py-1"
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
                  <Trash2 />
                </Button>
              </li>
            </ul>
          </section>
        </template>
      </DialogBody>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          variant="outline"
          :disabled="saving"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          :disabled="
            saving || loading || !canReadEnrollments || Boolean(loadError)
          "
          @click="save"
        >
          <Loader2
            v-if="saving"
            class="animate-spin"
          />
          Simpan
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
