// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import { EMPTY_INVENTORY_METADATA } from '../../reference-data/types'
import type { InventoryAsset } from '../types'
import AssetForm from './AssetForm.vue'

const asset: InventoryAsset = {
  id: 'a-1',
  assetNumber: 'AST-1',
  name: 'Laptop Lab',
  categoryId: 'cat-1',
  purchaseDate: '2026-01-15',
  purchasePrice: 5000000,
  usefulLifeMonths: 0,
  version: 1,
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
  units: [],
  _count: { units: 1, available: 1 },
}

it('keeps unsaved edits when only the units change', async () => {
  const wrapper = mount(AssetForm, {
    props: { asset, metadata: EMPTY_INVENTORY_METADATA, disabled: false },
  })
  const name = wrapper.find<HTMLInputElement>('input')
  expect(name.element.value).toBe('Laptop Lab')
  await name.setValue('Laptop Baru')

  await wrapper.setProps({
    asset: {
      ...asset,
      version: 2,
      updatedAt: '2026-02-01T00:00:00Z',
      _count: { units: 2, available: 2 },
    },
  })
  await flushPromises()
  expect(name.element.value).toBe('Laptop Baru')

  await wrapper.setProps({ asset: { ...asset, name: 'Laptop Guru' } })
  await flushPromises()
  expect(name.element.value).toBe('Laptop Guru')
  wrapper.unmount()
})
