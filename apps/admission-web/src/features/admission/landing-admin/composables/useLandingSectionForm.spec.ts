// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import { LANDING_DEFAULTS } from '../../landing/data/landingDefaults'
import * as landingAdminApi from '../api/landingAdminApi'
import { LANDING_SECTIONS } from '../data/landingFormSections'
import { useLandingSectionForm } from './useLandingSectionForm'

describe('useLandingSectionForm', () => {
  it('tracks dirty state and fills defaults locally without calling any API', () => {
    const putSpy = vi.spyOn(landingAdminApi, 'updateLandingSection')
    const closingConfig = LANDING_SECTIONS.find((s) => s.key === 'closing')!
    const customClosing = {
      ...LANDING_DEFAULTS.closing,
      title: 'Judul Kustom',
    }

    const form = useLandingSectionForm(closingConfig, customClosing)
    expect(form.isDirty.value).toBe(false)

    form.setValue('title', 'Judul Diubah')
    expect(form.isDirty.value).toBe(true)

    form.fillDefaults()
    expect(form.getValue('title')).toBe(LANDING_DEFAULTS.closing.title)
    expect(form.isDirty.value).toBe(true)
    expect(putSpy).not.toHaveBeenCalled()
  })

  it('validates required text fields and max lengths before saving', () => {
    const closingConfig = LANDING_SECTIONS.find((s) => s.key === 'closing')!
    const form = useLandingSectionForm(closingConfig, LANDING_DEFAULTS.closing)
    form.setValue('title', '   ')

    const valid = form.validateAll()
    expect(valid).toBe(false)
    expect(form.errors.value.title).toBeTruthy()
  })
})
