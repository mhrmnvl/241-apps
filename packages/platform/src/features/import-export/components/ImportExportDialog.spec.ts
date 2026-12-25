// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import ImportExportDialog from './ImportExportDialog.vue'

async function openDialog(hideExport?: boolean) {
  mount(ImportExportDialog, {
    attachTo: document.body,
    props: {
      open: true,
      isProcessing: false,
      hideExport,
      labels: {
        dialogDescription: 'Kelola data siswa.',
        importTabLabel: 'Impor Siswa',
        exportHeading: 'Ekspor siswa',
        exportDescription: 'Unduh semua siswa.',
      },
    },
  })
  await flushPromises()
  return document.body.textContent ?? ''
}

describe('ImportExportDialog', () => {
  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('offers the export unless the user may not export', async () => {
    expect(await openDialog()).toContain('Ekspor Data')
    document.body.innerHTML = ''
    const text = await openDialog(true)
    expect(text).not.toContain('Ekspor Data')
    expect(text).toContain('Mulai Impor')
  })
})
