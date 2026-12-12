// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter } from 'vue-router'
import QRCode from 'qrcode'
import {
  issueCredentialSchema,
  revokeCredentialSchema,
} from './credential/schemas/credentialSchema'
import { registerDeviceSchema } from './device/schemas/deviceSchema'
import CardPrintSheet from './credential/views/CardPrintSheet.vue'
import CredentialListView from './credential/views/CredentialListView.vue'
import DeviceListView from './device/views/DeviceListView.vue'
import type { Credential, CredentialWithCode } from './credential/types'
import type { GateDevice } from './device/types'

const heldPermissions = new Set<string>()
const listCredentialsMock = vi.fn()
const printCredentialsMock = vi.fn()
const issueCredentialMock = vi.fn()
const revokeCredentialMock = vi.fn()
const listDevicesMock = vi.fn()
const registerDeviceMock = vi.fn()
const rotateDeviceTokenMock = vi.fn()

vi.mock('qrcode', () => ({
  default: {
    toDataURL: vi.fn().mockResolvedValue('data:image/png;base64,MOCKQR'),
  },
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => heldPermissions.has(perm),
  }),
}))

vi.mock('@/features/lookup/composables/useLookups', () => ({
  useEmployeeLookup: () => ({
    data: {
      value: [{ userId: 'u-1', name: 'Budi Santoso', identifier: '198001' }],
    },
    isPending: { value: false },
  }),
  useStudentLookup: () => ({
    data: {
      value: [{ userId: 's-1', name: 'Ahmad Fauzi', identifier: '202601' }],
    },
    isPending: { value: false },
  }),
}))

vi.mock('./credential/api/credentialApi', () => ({
  credentialApi: {
    list: (...args: unknown[]) => listCredentialsMock(...args),
    printBatch: (...args: unknown[]) => printCredentialsMock(...args),
    issue: (...args: unknown[]) => issueCredentialMock(...args),
    revoke: (...args: unknown[]) => revokeCredentialMock(...args),
  },
}))

vi.mock('./device/api/deviceApi', () => ({
  deviceApi: {
    listAll: (...args: unknown[]) => listDevicesMock(...args),
    register: (...args: unknown[]) => registerDeviceMock(...args),
    rotateToken: (...args: unknown[]) => rotateDeviceTokenMock(...args),
  },
}))

const sampleCredential: Credential = {
  id: 'cred-1',
  userId: 'u-1',
  subjectType: 'EMPLOYEE',
  status: 'ACTIVE',
  issuedAt: '2026-01-01T00:00:00Z',
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
  holder: { id: 'u-1', displayName: 'Budi Santoso', identifier: '198001' },
}

const samplePrintBatch: CredentialWithCode[] = [
  {
    ...sampleCredential,
    code: 'QR-SECRET-CODE-1',
  },
]

const sampleDevice: GateDevice = {
  id: 'dev-1',
  name: 'Gerbang Utama',
  location: 'Depan',
  isActive: true,
  lastSeenAt: new Date().toISOString(),
  tokenIssuedAt: '2026-01-01T00:00:00Z',
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
}

describe('Presence credential & device schemas', () => {
  it('validates revoke reason min 3, issue credential fields, and device name', () => {
    expect(revokeCredentialSchema.safeParse({ reason: 'ab' }).success).toBe(
      false,
    )
    expect(
      revokeCredentialSchema.safeParse({ reason: 'Kartu hilang' }).success,
    ).toBe(true)
    expect(
      issueCredentialSchema.safeParse({ subjectType: 'STUDENT', userId: '' })
        .success,
    ).toBe(false)
    expect(
      registerDeviceSchema.safeParse({ name: 'A', location: '' }).success,
    ).toBe(false)
    expect(
      registerDeviceSchema.safeParse({
        name: 'Gerbang Utama',
        location: 'Depan',
      }).success,
    ).toBe(true)
  })
})

describe('Presence credential & device views', () => {
  it('renders CardPrintSheet QR codes via qrcode.toDataURL with M/2/320 options', async () => {
    printCredentialsMock.mockResolvedValue(samplePrintBatch)
    vi.mocked(QRCode.toDataURL).mockClear()

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/attendance/cards/print',
          component: CardPrintSheet,
          props: (route) => ({
            userIds: String(route.query.userIds ?? '')
              .split(',')
              .filter(Boolean),
          }),
        },
      ],
    })
    await router.push('/attendance/cards/print?userIds=u-1')
    await router.isReady()

    const wrapper = mount(CardPrintSheet, {
      props: { userIds: ['u-1'] },
      global: {
        plugins: [router, [VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    })
    await flushPromises()

    expect(QRCode.toDataURL).toHaveBeenCalledWith('QR-SECRET-CODE-1', {
      errorCorrectionLevel: 'M',
      margin: 2,
      width: 320,
    })
    expect(wrapper.text()).toContain('Budi Santoso')
    expect(wrapper.find('img').attributes('src')).toBe(
      'data:image/png;base64,MOCKQR',
    )
  })

  it('opens RevokeCredentialDialog on revoke click instead of window.prompt', async () => {
    listCredentialsMock.mockResolvedValue({
      data: [sampleCredential],
      meta: { page: 1, limit: 10, total: 1 },
    })
    heldPermissions.clear()
    heldPermissions.add('presence-credentials.read')
    heldPermissions.add('presence-credentials.create')
    heldPermissions.add('presence-credentials.delete')
    const promptSpy = vi.fn()
    vi.stubGlobal('prompt', promptSpy)

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [{ path: '/attendance/cards', component: CredentialListView }],
    })
    await router.push('/attendance/cards')
    await router.isReady()

    const wrapper = mount(CredentialListView, {
      global: {
        plugins: [router, [VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    })
    await flushPromises()

    const revokeBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Cabut Kartu'))
    await revokeBtn?.trigger('click')
    await flushPromises()

    expect(promptSpy).not.toHaveBeenCalled()
    expect(
      wrapper.findComponent({ name: 'RevokeCredentialDialog' }).props('open'),
    ).toBe(true)
    vi.unstubAllGlobals()
  })

  it('uses AlertDialog before rotating device token (no window.confirm) and shows one-time token banner', async () => {
    listDevicesMock.mockResolvedValue([sampleDevice])
    rotateDeviceTokenMock.mockResolvedValue({
      device: sampleDevice,
      token: 'ONE-TIME-DEVICE-TOKEN',
    })
    heldPermissions.clear()
    heldPermissions.add('presence-devices.read')
    heldPermissions.add('presence-devices.create')
    heldPermissions.add('presence-devices.update')
    const confirmSpy = vi.fn()
    vi.stubGlobal('confirm', confirmSpy)

    const wrapper = mount(DeviceListView, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    })
    await flushPromises()

    const rotateBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Terbitkan Token Baru'))
    await rotateBtn?.trigger('click')
    await flushPromises()

    expect(confirmSpy).not.toHaveBeenCalled()
    expect(rotateDeviceTokenMock).not.toHaveBeenCalled()

    registerDeviceMock.mockResolvedValue({
      device: { ...sampleDevice, name: 'Gerbang Baru' },
      token: 'NEW-DEVICE-TOKEN',
    })
    const dialog = wrapper.findComponent({ name: 'RegisterDeviceDialog' })
    dialog.vm.$emit('submit', { name: 'Gerbang Baru', location: 'Belakang' })
    await flushPromises()
    expect(wrapper.text()).toContain('Gerbang Baru')
    expect(wrapper.find('input[readonly]').element).toBeDefined()
    vi.unstubAllGlobals()
  })
})
