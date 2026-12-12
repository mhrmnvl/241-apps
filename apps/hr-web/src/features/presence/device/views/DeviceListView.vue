<script setup lang="ts">
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { AlertTriangle, Check, Copy, Plus } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Input } from '@mts241alikhlash/ui/input'
import { notifyHrError } from '@/shared/api/errorMessage'
import { createDeviceColumns } from '../components/deviceColumns'
import RegisterDeviceDialog from '../components/RegisterDeviceDialog.vue'
import { useDeviceMutations, useDevices } from '../composables/useDevices'
import type { CreateDeviceInput, DeviceWithToken, GateDevice } from '../types'

const { can } = useRoleGuard()
const devicesQuery = useDevices()
const { registerMutation, rotateTokenMutation } = useDeviceMutations()

const showForm = ref(false)
const copied = ref(false)
const lastIssued = ref<DeviceWithToken | null>(null)
const rotateDialogOpen = ref(false)
const rotatingDevice = ref<GateDevice | null>(null)

const devices = computed(() => devicesQuery.data.value ?? [])

async function handleRegister(payload: CreateDeviceInput) {
  try {
    lastIssued.value = await registerMutation.mutateAsync(payload)
    copied.value = false
    showForm.value = false
    toast.success('Perangkat gerbang berhasil didaftarkan.')
  } catch (error: unknown) {
    notifyHrError(error, 'Gagal mendaftarkan perangkat gerbang.')
  }
}

function requestRotate(device: GateDevice) {
  rotatingDevice.value = device
  rotateDialogOpen.value = true
}

async function confirmRotate() {
  if (!rotatingDevice.value) return
  try {
    lastIssued.value = await rotateTokenMutation.mutateAsync(
      rotatingDevice.value.id,
    )
    copied.value = false
    rotateDialogOpen.value = false
    rotatingDevice.value = null
    toast.success('Token baru berhasil diterbitkan.')
  } catch (error: unknown) {
    notifyHrError(error, 'Gagal menerbitkan token baru.')
  }
}

async function copyToken() {
  if (!lastIssued.value) return
  await navigator.clipboard.writeText(lastIssued.value.token)
  copied.value = true
  toast.success('Token disalin ke clipboard.')
}

function clearIssuedToken() {
  lastIssued.value = null
  copied.value = false
}

const tableColumns = computed(() =>
  createDeviceColumns(can('presence-devices.update'), requestRotate),
)
</script>

<template>
  <div class="px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Perangkat Gerbang</CardTitle>
        <Button
          v-if="can('presence-devices.create')"
          @click="showForm = true"
        >
          <Plus class="h-4 w-4" />
          Daftarkan Gerbang
        </Button>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-6"
      >
        <div
          v-if="lastIssued"
          class="space-y-3 rounded-lg border border-warning/30 bg-warning/10 p-4 text-warning"
        >
          <div class="flex items-start gap-2 text-xs font-medium md:text-sm">
            <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
            <p>
              Token untuk
              <strong class="font-semibold">{{
                lastIssued.device.name
              }}</strong>
              hanya ditampilkan sekali. Masukkan ke kiosk sekarang. Jika hilang,
              terbitkan token baru.
            </p>
          </div>
          <div class="flex gap-2">
            <Input
              :model-value="lastIssued.token"
              readonly
            />
            <Button
              variant="outline"
              type="button"
              @click="void copyToken()"
            >
              <Check
                v-if="copied"
                class="h-4 w-4"
              />
              <Copy
                v-else
                class="h-4 w-4"
              />
            </Button>
            <Button
              variant="outline"
              type="button"
              @click="clearIssuedToken"
            >
              Selesai
            </Button>
          </div>
        </div>

        <DataTable
          :columns="tableColumns"
          :data="devices"
          :is-loading="devicesQuery.isPending.value"
          item-label="perangkat gerbang"
        >
          <template #empty>
            <DataTableEmpty message="Belum ada perangkat gerbang terdaftar." />
          </template>
        </DataTable>
      </CardContent>
    </Card>

    <RegisterDeviceDialog
      v-if="can('presence-devices.create')"
      v-model:open="showForm"
      :is-saving="registerMutation.isPending.value"
      @submit="void handleRegister($event)"
    />

    <AlertDialog v-model:open="rotateDialogOpen">
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Terbitkan Token Baru?</AlertDialogTitle>
          <AlertDialogDescription>
            Terbitkan token baru untuk gerbang "<span
              class="font-medium text-foreground"
              >{{ rotatingDevice?.name }}</span
            >"? Token lama akan langsung tidak berlaku.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Batal</AlertDialogCancel>
          <AlertDialogAction @click="void confirmRotate()">
            Terbitkan Token
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
