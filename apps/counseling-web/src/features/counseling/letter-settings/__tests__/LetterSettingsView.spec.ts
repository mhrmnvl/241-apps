// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import {
  SAMPLE_SETTINGS,
  SAMPLE_SIGNERS,
  SAMPLE_COUNTERS,
  FIRST_SIGNER,
  type LetterSignerDto,
} from './letterSettingsFixtures'
import { counselingClient } from '@/shared/api/clients'
import { letterSettingsApi } from '../api/letterSettingsApi'
import LetterSettingsView from '../views/LetterSettingsView.vue'

async function mountSettingsView() {
  setActivePinia(createPinia())
  const authStore = useAuthStore()
  authStore.setUser({
    id: 'usr-1',
    username: 'admin',
    isActive: true,
    name: 'Admin BK',
    roles: [],
    permissions: [
      'counseling-letters.read',
      'counseling-letters.settings',
      'counseling-dashboard.read',
    ],
  })

  vi.spyOn(counselingClient, 'GET').mockImplementation((path) => {
    if (path === '/counseling-letter-settings') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: SAMPLE_SETTINGS },
        response: new Response(null, { status: 200 }),
      })
    }
    if (path === '/counseling-signers') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: SAMPLE_SIGNERS },
        response: new Response(null, { status: 200 }),
      })
    }
    if (path === '/counseling-letter-settings/counters') {
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: SAMPLE_COUNTERS },
        response: new Response(null, { status: 200 }),
      })
    }
    return Promise.resolve({
      data: { statusCode: 200, message: 'Success', data: [] },
      response: new Response(null, { status: 200 }),
    })
  })

  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/letter-settings', component: LetterSettingsView }],
  })
  await router.push('/letter-settings')
  await router.isReady()

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const Host = defineComponent({
    setup() {
      return () => h(TooltipProvider, null, () => h(LetterSettingsView))
    },
  })

  const wrapper = mount(Host, {
    attachTo: document.body,
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
    },
  })
  await flushPromises()
  return { wrapper, router }
}

describe('LetterSettingsView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('renders letterhead form, signers list tab, and calendar-year counter floor tab', async () => {
    const { wrapper } = await mountSettingsView()

    const institutionInput = wrapper.find('input[name="institutionCode"]')
    expect(institutionInput.exists()).toBe(true)
    expect((institutionInput.element as HTMLInputElement).value).toBe('MTs-241')
    expect(
      (wrapper.find('input[name="numberPattern"]').element as HTMLInputElement)
        .value,
    ).toBe('{seq}/{inst}/{code}/{romanMonth}/{year}')

    const signersTab = wrapper
      .findAll('[role="tab"]')
      .find((el) => el.text().includes('Penandatangan'))
    expect(signersTab).toBeDefined()
    await signersTab?.trigger('mousedown', { button: 0 })
    await flushPromises()

    expect(wrapper.text()).toContain('H. Rahmat Hidayat, M.Pd.')
    expect(wrapper.text()).toContain('Kepala Madrasah')

    const countersTab = wrapper
      .findAll('[role="tab"]')
      .find((el) => el.text().includes('Urutan Nomor'))
    expect(countersTab).toBeDefined()
    await countersTab?.trigger('mousedown', { button: 0 })
    await flushPromises()

    expect(wrapper.text()).toContain('Panggilan Orang Tua')
    expect(wrapper.text()).toContain('SDIS')
    expect(wrapper.text()).toContain('12')

    wrapper.unmount()
  })

  it('preserves logo file on upload failure, clears only on success, and serializes multipart FormData cleanly', async () => {
    const postSpy = vi
      .spyOn(counselingClient, 'POST')
      .mockRejectedValueOnce(new Error('Upload error'))
      .mockResolvedValueOnce({
        data: { statusCode: 200, message: 'Success', data: SAMPLE_SETTINGS },
        response: new Response(null, { status: 200 }),
      })
      .mockResolvedValueOnce({
        data: {
          statusCode: 200,
          message: 'Success',
          data: FIRST_SIGNER,
        },
        response: new Response(null, { status: 200 }),
      })

    const { wrapper } = await mountSettingsView()

    const logoInput = wrapper.find('input[aria-label="Unggah Logo Madrasah"]')
    const file = new File(['png'], 'logo.png', { type: 'image/png' })
    Object.defineProperty(logoInput.element, 'files', {
      value: [file],
      configurable: true,
    })
    await logoInput.trigger('change')
    await flushPromises()

    const uploadBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Unggah Logo Madrasah'))
    await uploadBtn?.trigger('click')
    await flushPromises()

    expect(postSpy).toHaveBeenCalledTimes(1)
    expect(wrapper.text()).toContain('logo.png')

    await uploadBtn?.trigger('click')
    await flushPromises()

    expect(postSpy).toHaveBeenCalledTimes(2)
    expect(wrapper.text()).not.toContain('logo.png')

    const firstInit = Reflect.get(postSpy.mock.calls[0] ?? [], 1)
    const serializer =
      firstInit && typeof firstInit === 'object'
        ? Reflect.get(firstInit, 'bodySerializer')
        : undefined
    expect(typeof serializer).toBe('function')
    const form =
      typeof serializer === 'function'
        ? (serializer as () => unknown)()
        : undefined
    expect(form).toBeInstanceOf(FormData)
    if (form instanceof FormData) {
      const entry = form.get('file')
      expect(entry).toBeInstanceOf(File)
      if (entry instanceof File) {
        expect(entry.name).toBe('logo.png')
        expect(entry.type).toBe('image/png')
      }
    }

    await letterSettingsApi.uploadSignerSignature('sig-1', file)
    expect(postSpy).toHaveBeenCalledWith(
      '/counseling-signers/{id}/signature',
      expect.objectContaining({
        params: { path: { id: 'sig-1' } },
      }),
    )

    wrapper.unmount()
  })

  it('updates signature preview reactively in SignerFormDialog without wiping unsaved form edits', async () => {
    let currentSigners: LetterSignerDto[] = [{ ...FIRST_SIGNER }]
    setActivePinia(createPinia())
    const authStore = useAuthStore()
    authStore.setUser({
      id: 'usr-1',
      username: 'admin',
      isActive: true,
      name: 'Admin BK',
      roles: [],
      permissions: [
        'counseling-letters.read',
        'counseling-letters.settings',
        'counseling-dashboard.read',
      ],
    })

    vi.spyOn(counselingClient, 'GET').mockImplementation((path) => {
      if (path === '/counseling-letter-settings') {
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: SAMPLE_SETTINGS },
          response: new Response(null, { status: 200 }),
        })
      }
      if (path === '/counseling-signers') {
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: currentSigners },
          response: new Response(null, { status: 200 }),
        })
      }
      if (path === '/counseling-letter-settings/counters') {
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: SAMPLE_COUNTERS },
          response: new Response(null, { status: 200 }),
        })
      }
      if (path === '/counseling-attachments/{id}/content') {
        return Promise.resolve({
          data: new Blob(['sig'], { type: 'image/png' }),
          response: new Response(null, { status: 200 }),
        })
      }
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: [] },
        response: new Response(null, { status: 200 }),
      })
    })
    vi.spyOn(URL, 'createObjectURL').mockImplementation(() => 'blob:sig-url')
    vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => undefined)
    vi.spyOn(counselingClient, 'POST').mockImplementation(() => {
      const updated = { ...FIRST_SIGNER, signatureAttachmentId: 'att-sig-new' }
      currentSigners = [updated]
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: updated },
        response: new Response(null, { status: 200 }),
      })
    })

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [{ path: '/letter-settings', component: LetterSettingsView }],
    })
    await router.push('/letter-settings?tab=signers')
    await router.isReady()

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapper = mount(
      defineComponent({
        setup() {
          return () => h(TooltipProvider, null, () => h(LetterSettingsView))
        },
      }),
      {
        attachTo: document.body,
        global: {
          plugins: [router, [VueQueryPlugin, { queryClient }]],
        },
      },
    )
    await flushPromises()

    const actionTrigger = wrapper.find('[data-slot="dropdown-menu-trigger"]')
    await actionTrigger.trigger('click')
    await flushPromises()

    const editMenuItem = Array.from(
      document.body.querySelectorAll('[role="menuitem"]'),
    ).find((el) => el.textContent?.includes('Ubah'))
    editMenuItem?.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()

    const nameInput =
      document.body.querySelector<HTMLInputElement>('input[name="name"]')
    expect(nameInput).not.toBeNull()
    if (nameInput) {
      nameInput.value = 'Nama Belum Disimpan'
      nameInput.dispatchEvent(new Event('input', { bubbles: true }))
    }
    await flushPromises()

    const sigInput = document.body.querySelector<HTMLInputElement>(
      'input[aria-label="Unggah tanda tangan"]',
    )
    expect(sigInput).not.toBeNull()
    const file = new File(['sig'], 'ttd.png', { type: 'image/png' })
    if (sigInput) {
      Object.defineProperty(sigInput, 'files', {
        value: [file],
        configurable: true,
      })
      sigInput.dispatchEvent(new Event('change', { bubbles: true }))
    }
    await flushPromises()

    const uploadBtn = Array.from(document.body.querySelectorAll('button')).find(
      (b) => b.textContent?.includes('Unggah Gambar Tanda Tangan'),
    )
    uploadBtn?.click()
    await flushPromises()

    const img = document.body.querySelector<HTMLImageElement>(
      '[data-slot="dialog-content"] img[alt^="Tanda tangan"]',
    )
    expect(img).not.toBeNull()
    expect(img?.getAttribute('src')).toBe('blob:sig-url')
    expect(
      document.body.querySelector<HTMLInputElement>('input[name="name"]')
        ?.value,
    ).toBe('Nama Belum Disimpan')

    wrapper.unmount()
  })

  it('handles set-default signer rejection without unhandled promise rejections', async () => {
    setActivePinia(createPinia())
    const authStore = useAuthStore()
    authStore.setUser({
      id: 'usr-1',
      username: 'admin',
      isActive: true,
      name: 'Admin BK',
      roles: [],
      permissions: ['counseling-letters.read', 'counseling-letters.settings'],
    })

    vi.spyOn(counselingClient, 'GET').mockImplementation((path) => {
      if (path === '/counseling-signers') {
        return Promise.resolve({
          data: {
            statusCode: 200,
            message: 'Success',
            data: [{ ...FIRST_SIGNER, id: 'sig-2', isDefault: false }],
          },
          response: new Response(null, { status: 200 }),
        })
      }
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: SAMPLE_SETTINGS },
        response: new Response(null, { status: 200 }),
      })
    })
    const patchSpy = vi
      .spyOn(counselingClient, 'PATCH')
      .mockRejectedValue(new Error('Set default failed'))

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [{ path: '/letter-settings', component: LetterSettingsView }],
    })
    await router.push('/letter-settings?tab=signers')
    await router.isReady()

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapper = mount(
      defineComponent({
        setup() {
          return () => h(TooltipProvider, null, () => h(LetterSettingsView))
        },
      }),
      {
        attachTo: document.body,
        global: {
          plugins: [router, [VueQueryPlugin, { queryClient }]],
        },
      },
    )
    await flushPromises()

    await wrapper.find('[data-slot="dropdown-menu-trigger"]').trigger('click')
    await flushPromises()

    const setDefaultItem = Array.from(
      document.body.querySelectorAll('[role="menuitem"]'),
    ).find((el) => el.textContent?.includes('Jadikan Default Slot'))
    setDefaultItem?.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()

    expect(patchSpy).toHaveBeenCalledTimes(1)
    wrapper.unmount()
  })
})
