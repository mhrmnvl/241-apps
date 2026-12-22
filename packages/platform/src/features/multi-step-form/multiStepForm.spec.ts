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

  it('keeps the region codes with the address and never requires them', () => {
    const { address, hasAddress, validateAddress } = useAddressSubform()
    address.value.provinceCode = '32'
    expect(hasAddress.value).toBe(false)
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
