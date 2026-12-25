// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { routes } from '@/app/providers/router/routes'
import SebSettingsView from './SebSettingsView.vue'
import type * as SebModule from '@/shared/seb'
import type { SebProof } from '@/shared/seb'

const { list, create, generate, update, remove, check, isInSeb, readSebProof } =
  vi.hoisted(() => ({
    list: vi.fn(),
    create: vi.fn(),
    generate: vi.fn(),
    update: vi.fn(),
    remove: vi.fn(),
    check: vi.fn(),
    isInSeb: vi.fn(),
    readSebProof: vi.fn(),
  }))

vi.mock('../api/examSebApi', () => ({
  examSebApi: { list, create, generate, update, remove, check },
  sebFileUrl: (id: string) => `/public/seb-configs/${id}/file`,
}))

vi.mock('@/shared/seb', async (importOriginal) => ({
  ...(await importOriginal<typeof SebModule>()),
  isInSeb,
  readSebProof,
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const button = defineComponent({
  props: { variant: String, disabled: Boolean, type: String },
  template:
    '<button :type="type || \'button\'" :disabled="disabled"><slot /></button>',
})
const dialog = defineComponent({
  props: { open: Boolean },
  template: '<div v-if="open"><slot /></div>',
})
const toggle = defineComponent({
  props: { modelValue: Boolean },
  emits: ['update:modelValue'],
  template:
    '<button type="button" role="switch" :aria-checked="String(modelValue)" @click="$emit(\'update:modelValue\', !modelValue)" />',
})

const stubs = {
  Button: button,
  Card: passthrough,
  CardHeader: passthrough,
  CardTitle: passthrough,
  CardContent: passthrough,
  Switch: toggle,
  Dialog: dialog,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  AlertDialog: dialog,
  AlertDialogContent: passthrough,
  AlertDialogHeader: passthrough,
  AlertDialogTitle: passthrough,
  AlertDialogDescription: passthrough,
  AlertDialogFooter: passthrough,
  AlertDialogCancel: button,
  AlertDialogAction: button,
}

const sample = [
  {
    id: 'id-1',
    name: 'Ujian Semester',
    configKey: 'abcdef1234567890abcdef1234567890',
    isActive: true,
    createdAt: '2026-11-13T00:00:00.000Z',
    updatedAt: '2026-11-13T00:00:00.000Z',
  },
]

const proof: SebProof = {
  configKeyHash: 'h'.repeat(64),
  pageUrl: 'https://x/my-exams',
}

beforeEach(() => {
  vi.clearAllMocks()
  list.mockResolvedValue(sample)
  isInSeb.mockReturnValue(false)
  readSebProof.mockResolvedValue(proof)
})

describe('SebSettingsView', () => {
  it('lists each configuration with name, first 8 key characters and an active switch', async () => {
    const wrapper = mount(SebSettingsView, { global: { stubs } })
    await flushPromises()

    expect(list).toHaveBeenCalled()
    expect(wrapper.text()).toContain('Ujian Semester')
    expect(wrapper.text()).toContain('abcdef12…')
    expect(wrapper.text()).not.toContain('abcdef1234567890')
    expect(wrapper.get('[role="switch"]').attributes('aria-checked')).toBe(
      'true',
    )
    wrapper.unmount()
  })

  it('adds a configuration from the dialog with name, configKey and file', async () => {
    create.mockResolvedValue(sample[0])
    const wrapper = mount(SebSettingsView, { global: { stubs } })
    await flushPromises()

    await wrapper.get('[data-test="seb-add"]').trigger('click')
    await wrapper.get('[data-test="seb-name"]').setValue('Ujian Akhir')
    await wrapper.get('[data-test="seb-key"]').setValue('k'.repeat(64))
    const file = new File(['x'], 'ujian.seb')
    const input = wrapper.get('[data-test="seb-file"] input')
    Object.defineProperty(input.element, 'files', { value: [file] })
    await input.trigger('change')
    await wrapper.get('[data-testid="seb-submit"]').trigger('submit')
    await flushPromises()

    await vi.waitFor(() =>
      expect(create).toHaveBeenCalledWith({
        name: 'Ujian Akhir',
        configKey: 'k'.repeat(64),
        file,
      }),
    )
    wrapper.unmount()
  })

  it('builds a configuration on the server from a name and an optional quit password', async () => {
    generate.mockResolvedValue({ ...sample[0], id: 'id-2', name: 'Ujian Web' })
    const wrapper = mount(SebSettingsView, { global: { stubs } })
    await flushPromises()

    await wrapper.get('[data-test="seb-generate"]').trigger('click')
    await wrapper.get('[data-test="seb-generate-name"]').setValue('Ujian Web')
    await wrapper
      .get('[data-test="seb-generate-password"]')
      .setValue('rahasia123')
    await wrapper.get('[data-testid="seb-generate-submit"]').trigger('submit')
    await flushPromises()

    await vi.waitFor(() =>
      expect(generate).toHaveBeenCalledWith({
        name: 'Ujian Web',
        quitPassword: 'rahasia123',
      }),
    )
    expect(wrapper.text()).toContain('Ujian Web')
    wrapper.unmount()
  })

  it('leaves the quit password out when it is empty', async () => {
    generate.mockResolvedValue(sample[0])
    const wrapper = mount(SebSettingsView, { global: { stubs } })
    await flushPromises()

    await wrapper.get('[data-test="seb-generate"]').trigger('click')
    await wrapper.get('[data-test="seb-generate-name"]').setValue('Ujian Web')
    await wrapper.get('[data-testid="seb-generate-submit"]').trigger('submit')
    await flushPromises()

    await vi.waitFor(() =>
      expect(generate).toHaveBeenCalledWith({ name: 'Ujian Web' }),
    )
    wrapper.unmount()
  })

  it('refuses a quit password shorter than six characters', async () => {
    const wrapper = mount(SebSettingsView, { global: { stubs } })
    await flushPromises()

    await wrapper.get('[data-test="seb-generate"]').trigger('click')
    await wrapper.get('[data-test="seb-generate-name"]').setValue('Ujian Web')
    await wrapper.get('[data-test="seb-generate-password"]').setValue('abc')
    await wrapper.get('[data-testid="seb-generate-submit"]').trigger('submit')

    await vi.waitFor(() =>
      expect(wrapper.text()).toContain(
        'Sandi keluar 6–100 karakter, atau kosongkan.',
      ),
    )
    expect(generate).not.toHaveBeenCalled()
    wrapper.unmount()
  })

  it('offers each configuration file for download', async () => {
    const wrapper = mount(SebSettingsView, { global: { stubs } })
    await flushPromises()

    expect(
      wrapper.get('[data-test="seb-download-id-1"]').attributes('href'),
    ).toBe('/public/seb-configs/id-1/file')
    wrapper.unmount()
  })

  it('toggles active with a PATCH body of { active }', async () => {
    update.mockResolvedValue({ ...sample[0], isActive: false })
    const wrapper = mount(SebSettingsView, { global: { stubs } })
    await flushPromises()

    await wrapper.get('[role="switch"]').trigger('click')
    await flushPromises()

    expect(update).toHaveBeenCalledWith('id-1', { isActive: false })
    wrapper.unmount()
  })

  it('asks for confirmation before deleting', async () => {
    remove.mockResolvedValue(undefined)
    const wrapper = mount(SebSettingsView, { global: { stubs } })
    await flushPromises()

    await wrapper.get('[data-test="seb-delete-id-1"]').trigger('click')
    expect(remove).not.toHaveBeenCalled()

    await wrapper.get('[data-test="seb-delete-confirm"]').trigger('click')
    await flushPromises()

    expect(remove).toHaveBeenCalledWith('id-1')
    wrapper.unmount()
  })

  it('tells the admin to open the page from SEB when the test runs outside SEB', async () => {
    const wrapper = mount(SebSettingsView, { global: { stubs } })
    await flushPromises()

    await wrapper.get('[data-test="seb-test"]').trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('Buka halaman ini dari Safe Exam Browser.')
    expect(check).not.toHaveBeenCalled()
    wrapper.unmount()
  })

  it('checks the proof inside SEB and shows the matched configuration name', async () => {
    isInSeb.mockReturnValue(true)
    check.mockResolvedValue({ matched: true, configName: 'Ujian Semester' })
    const wrapper = mount(SebSettingsView, { global: { stubs } })
    await flushPromises()

    await wrapper.get('[data-test="seb-test"]').trigger('click')
    await flushPromises()

    expect(check).toHaveBeenCalledWith({ seb: proof })
    expect(wrapper.text()).toContain('Ujian Semester')
    wrapper.unmount()
  })

  it('shows the no-match message when inside SEB nothing matches', async () => {
    isInSeb.mockReturnValue(true)
    check.mockResolvedValue({ matched: false, configName: null })
    const wrapper = mount(SebSettingsView, { global: { stubs } })
    await flushPromises()

    await wrapper.get('[data-test="seb-test"]').trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain(
      'Tidak cocok dengan konfigurasi aktif mana pun.',
    )
    wrapper.unmount()
  })

  it('requires exam-settings.manage on /settings/seb', () => {
    const router = createRouter({ history: createMemoryHistory(), routes })
    const resolved = router.resolve('/settings/seb')
    expect(resolved.meta.requiredPermission).toBe('exam-settings.manage')
  })
})
