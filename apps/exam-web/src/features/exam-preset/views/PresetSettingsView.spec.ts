// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import PresetSettingsView from './PresetSettingsView.vue'
import { routes } from '@/app/providers/router/routes'

const { listPresets, updatePreset } = vi.hoisted(() => ({
  listPresets: vi.fn(),
  updatePreset: vi.fn(),
}))

const { toastError } = vi.hoisted(() => ({ toastError: vi.fn() }))
vi.mock('vue-sonner', () => ({
  toast: { error: toastError, success: vi.fn() },
}))

vi.mock('../api/examPresetApi', () => ({
  examPresetApi: {
    list: listPresets,
    update: updatePreset,
  },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const button = defineComponent({
  props: { variant: String, disabled: Boolean, type: String },
  template:
    '<button :type="type || \'button\'" :disabled="disabled"><slot /></button>',
})

const stubs = {
  Button: button,
  Card: passthrough,
  CardHeader: passthrough,
  CardTitle: passthrough,
  CardContent: passthrough,
  CardFooter: passthrough,
}

const samplePresets = [
  {
    type: 'DAILY' as const,
    category: 'NON_EXAM' as const,
    updatedAt: '2026-11-11T00:00:00.000Z',
    policy: {
      violationLimit: 5,
      focusThresholdMs: 20000,
      snapshotIntervalMs: 60000,
      heartbeatIntervalMs: 30000,
      gapRecordedMs: 60000,
      gapTokenMs: 600000,
      gapViolationFrom: 3,
      tokenSlotSeconds: 900,
      lateToleranceMinutes: 15,
      minSubmitMinutes: 0,
      shuffleQuestions: true,
      shuffleChoices: true,
      allowWeb: true,
    },
  },
  {
    type: 'ASSIGNMENT' as const,
    category: 'NON_EXAM' as const,
    updatedAt: '2026-11-11T00:00:00.000Z',
    policy: {
      violationLimit: 10,
      focusThresholdMs: 30000,
      snapshotIntervalMs: 120000,
      heartbeatIntervalMs: 60000,
      gapRecordedMs: 120000,
      gapTokenMs: 1800000,
      gapViolationFrom: 5,
      tokenSlotSeconds: 1800,
      lateToleranceMinutes: 15,
      minSubmitMinutes: 0,
      shuffleQuestions: true,
      shuffleChoices: true,
      allowWeb: true,
    },
  },
  {
    type: 'MIDTERM' as const,
    category: 'EXAM' as const,
    updatedAt: '2026-11-11T00:00:00.000Z',
    policy: {
      violationLimit: 3,
      focusThresholdMs: 15000,
      snapshotIntervalMs: 30000,
      heartbeatIntervalMs: 30000,
      gapRecordedMs: 60000,
      gapTokenMs: 300000,
      gapViolationFrom: 2,
      tokenSlotSeconds: 900,
      lateToleranceMinutes: 15,
      minSubmitMinutes: 0,
      shuffleQuestions: true,
      shuffleChoices: true,
      allowWeb: true,
    },
  },
  {
    type: 'FINAL' as const,
    category: 'EXAM' as const,
    updatedAt: '2026-11-11T00:00:00.000Z',
    policy: {
      violationLimit: 3,
      focusThresholdMs: 10000,
      snapshotIntervalMs: 20000,
      heartbeatIntervalMs: 20000,
      gapRecordedMs: 60000,
      gapTokenMs: 180000,
      gapViolationFrom: 1,
      tokenSlotSeconds: 600,
      lateToleranceMinutes: 15,
      minSubmitMinutes: 0,
      shuffleQuestions: true,
      shuffleChoices: true,
      allowWeb: true,
    },
  },
]

describe('PresetSettingsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    listPresets.mockResolvedValue(samplePresets)
  })

  it('renders 4 presets with type labels and the note "Berlaku untuk kegiatan baru"', async () => {
    const wrapper = mount(PresetSettingsView, { global: { stubs } })
    await flushPromises()

    expect(listPresets).toHaveBeenCalled()
    const text = wrapper.text()
    expect(text).toContain('Ulangan Harian')
    expect(text).toContain('Tugas')
    expect(text).toContain('ASTS')
    expect(text).toContain('ASAS')
    expect(text).toContain('Berlaku untuk kegiatan baru')
    wrapper.unmount()
  })

  it('calls PATCH /exam-policy-presets/{type} when saving a preset', async () => {
    updatePreset.mockResolvedValue({
      ...samplePresets[2],
      policy: { ...samplePresets[2].policy, violationLimit: 4 },
    })
    const wrapper = mount(PresetSettingsView, { global: { stubs } })
    await flushPromises()

    const saveBtn = wrapper.get('[data-test="save-preset-MIDTERM"]')
    await saveBtn.trigger('click')
    await flushPromises()

    expect(updatePreset).toHaveBeenCalledWith(
      'MIDTERM',
      expect.objectContaining({
        violationLimit: 3,
        focusThresholdMs: 15000,
      }),
    )
    expect(updatePreset.mock.calls[0][1]).not.toHaveProperty(
      'snapshotIntervalMs',
    )
    wrapper.unmount()
  })

  it('requires exam-settings.manage on /settings/presets', () => {
    const router = createRouter({ history: createMemoryHistory(), routes })
    const resolved = router.resolve('/settings/presets')
    expect(resolved.meta.requiredPermission).toBe('exam-settings.manage')
  })

  it('refuses a value outside the allowed range without calling the server', async () => {
    listPresets.mockResolvedValue(structuredClone(samplePresets))
    const wrapper = mount(PresetSettingsView, { global: { stubs } })
    await flushPromises()

    await wrapper
      .get('input[aria-label="Batas pelanggaran ASTS"]')
      .setValue('11')
    await wrapper.get('[data-test="save-preset-MIDTERM"]').trigger('click')
    await flushPromises()

    expect(updatePreset).not.toHaveBeenCalled()
    expect(toastError).toHaveBeenCalledWith('Batas pelanggaran: Maksimal 10')
    wrapper.unmount()
  })

  it('puts the saved value back when saving fails', async () => {
    listPresets.mockResolvedValue(structuredClone(samplePresets))
    updatePreset.mockRejectedValue(new Error('Network Error'))
    const wrapper = mount(PresetSettingsView, { global: { stubs } })
    await flushPromises()

    const input = wrapper.get('input[aria-label="Batas pelanggaran ASTS"]')
    await input.setValue('9')
    expect((input.element as HTMLInputElement).value).toBe('9')
    await wrapper.get('[data-test="save-preset-MIDTERM"]').trigger('click')
    await flushPromises()

    expect((input.element as HTMLInputElement).value).toBe('3')
    wrapper.unmount()
  })

  it('keeps the new value as the baseline after a successful save', async () => {
    listPresets.mockResolvedValue(structuredClone(samplePresets))
    updatePreset.mockResolvedValueOnce({
      ...samplePresets[2],
      policy: { ...samplePresets[2].policy, violationLimit: 4 },
    })
    updatePreset.mockRejectedValueOnce(new Error('Network Error'))
    const wrapper = mount(PresetSettingsView, { global: { stubs } })
    await flushPromises()

    const input = () =>
      wrapper.get('input[aria-label="Batas pelanggaran ASTS"]')
    await input().setValue('4')
    await wrapper.get('[data-test="save-preset-MIDTERM"]').trigger('click')
    await flushPromises()
    await input().setValue('8')
    await wrapper.get('[data-test="save-preset-MIDTERM"]').trigger('click')
    await flushPromises()

    expect((input().element as HTMLInputElement).value).toBe('4')
    wrapper.unmount()
  })

  it('shows the five new policy fields and sends them on save', async () => {
    updatePreset.mockResolvedValue(samplePresets[2])
    const wrapper = mount(PresetSettingsView, { global: { stubs } })
    await flushPromises()

    expect(wrapper.text()).toContain('Toleransi terlambat')
    expect(wrapper.text()).toContain('Izinkan lewat web (SEB)')
    const late = wrapper.get('input[aria-label="Toleransi terlambat ASTS"]')
    expect((late.element as HTMLInputElement).value).toBe('15')

    await wrapper
      .get('button[role="switch"][aria-label="Izinkan lewat web (SEB) ASTS"]')
      .trigger('click')
    await wrapper.get('[data-test="save-preset-MIDTERM"]').trigger('click')
    await flushPromises()

    expect(updatePreset).toHaveBeenCalledWith(
      'MIDTERM',
      expect.objectContaining({
        lateToleranceMinutes: 15,
        minSubmitMinutes: 0,
        shuffleQuestions: true,
        shuffleChoices: true,
        allowWeb: false,
      }),
    )
    expect(Object.keys(updatePreset.mock.calls[0][1])).toHaveLength(12)
    wrapper.unmount()
  })
})
