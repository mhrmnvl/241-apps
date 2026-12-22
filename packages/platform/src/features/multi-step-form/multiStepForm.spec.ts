import { describe, expect, it, vi } from 'vitest'
import { useAddressSubform } from './composables/useAddressSubform'
import { useDynamicEntryList } from './composables/useDynamicEntryList'
import { useMultiStepForm } from './composables/useMultiStepForm'

describe('multi-step-form composables', () => {
  it('validates step gates before advancing and allows going back', async () => {
    const onCancel = vi.fn()
    const validFields = new Set<string>(['name'])
    const form = useMultiStepForm({
      steps: [
        { value: 1, title: 'Profil' },
        { value: 2, title: 'Kepegawaian' },
        { value: 3, title: 'Ringkasan' },
      ],
      validateField: (field) =>
        Promise.resolve({ valid: validFields.has(field) }),
      gates: [
        { fields: ['name', 'nik'], unlocksStep: 2 },
        { fields: ['employmentTypeId'], unlocksStep: 3 },
      ],
      onCancel,
    })

    await form.goToStep(2)
    expect(form.activeStep.value).toBe(1)

    validFields.add('nik')
    await form.goToStep(2)
    expect(form.activeStep.value).toBe(2)

    form.back()
    expect(form.activeStep.value).toBe(1)
    form.back()
    expect(onCancel).toHaveBeenCalledTimes(1)
  })

  it('skips address validation when street is empty and requires region codes when filled', () => {
    const { address, hasAddress, validateAddress } = useAddressSubform()
    expect(hasAddress.value).toBe(false)
    expect(validateAddress()).toBe(true)

    address.value.street = 'Jl. Merdeka 1'
    expect(hasAddress.value).toBe(true)
    expect(validateAddress()).toBe(false)

    address.value.provinceCode = '32'
    address.value.regencyCode = '3205'
    address.value.districtCode = '320501'
    address.value.villageCode = '3205012001'
    expect(validateAddress()).toBe(true)
  })

  it('adds and removes dynamic entries cleanly', () => {
    const list = useDynamicEntryList((idx) => ({ id: idx }))
    list.addItem()
    list.addItem()
    expect(list.items.value).toEqual([{ id: 0 }, { id: 1 }])
    list.removeItem(0)
    expect(list.items.value).toEqual([{ id: 1 }])
  })
})
