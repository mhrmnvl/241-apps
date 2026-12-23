// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import ImportExportActions from './ImportExportActions.vue'

function mountActions(canCreate: boolean, canImport: boolean) {
  return mount(ImportExportActions, {
    props: { createLabel: 'Tambah Siswa', canCreate, canImport },
  })
}

describe('ImportExportActions', () => {
  it('opens the create form and the import dialog', async () => {
    const wrapper = mountActions(true, true)
    for (const item of wrapper.findAll('button')) await item.trigger('click')
    expect(wrapper.text()).toContain('Tambah Siswa')
    expect(wrapper.emitted('create')).toHaveLength(1)
    expect(wrapper.emitted('openImportExport')).toHaveLength(1)
  })

  it('shows only what the user may do', () => {
    expect(mountActions(false, true).text()).not.toContain('Tambah Siswa')
    expect(mountActions(false, false).findAll('button')).toHaveLength(0)
  })
})
