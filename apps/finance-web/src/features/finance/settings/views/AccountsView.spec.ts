// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { accountsApi } from '../api/accountsApi'
import AccountsView from './AccountsView.vue'

vi.mock('../api/accountsApi', () => ({
  accountsApi: {
    listAccounts: vi.fn(),
    createAccount: vi.fn(),
    updateAccount: vi.fn(),
    setAccountStatus: vi.fn(),
    removeAccount: vi.fn(),
    listCashAccounts: vi.fn(),
    createCashAccount: vi.fn(),
    updateCashAccount: vi.fn(),
    setCashAccountStatus: vi.fn(),
  },
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const dialogStub = defineComponent({
  props: { open: Boolean },
  emits: ['update:open'],
  template: '<div v-if="open"><slot /></div>',
})
const selectStub = defineComponent({
  name: 'SelectStub',
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template: '<div :data-disabled="disabled"><slot /></div>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})
const comboboxStub = defineComponent({
  name: 'AppComboboxStub',
  props: {
    modelValue: String,
    options: Array,
    disabled: Boolean,
    placeholder: String,
  },
  emits: ['update:modelValue'],
  template:
    '<select :value="modelValue ?? \'\'" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="">{{ placeholder }}</option><option v-for="opt in options" :key="opt.value" :value="opt.value">{{ opt.label }}</option></select>',
})

const stubs = {
  Dialog: dialogStub,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  AlertDialog: dialogStub,
  AlertDialogContent: passthrough,
  AlertDialogHeader: passthrough,
  AlertDialogTitle: passthrough,
  AlertDialogDescription: passthrough,
  AlertDialogFooter: passthrough,
  Select: selectStub,
  SelectTrigger: passthrough,
  SelectValue: passthrough,
  SelectContent: passthrough,
  SelectItem: selectItemStub,
  AppCombobox: comboboxStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const sampleAccounts = [
  {
    id: 'coa-1100',
    code: '1100',
    name: 'Kas dan Bank',
    type: 'ASSET' as const,
    normalBalance: 'DEBIT' as const,
    restriction: null,
    parentId: null,
    isPosting: false,
    isSystem: true,
    isActive: true,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
  },
  {
    id: 'coa-1101',
    code: '1101',
    name: 'Kas Tunai Bendahara',
    type: 'ASSET' as const,
    normalBalance: 'DEBIT' as const,
    restriction: null,
    parentId: 'coa-1100',
    isPosting: true,
    isSystem: true,
    isActive: true,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
  },
  {
    id: 'coa-1105',
    code: '1105',
    name: 'Kas Bank Cadangan',
    type: 'ASSET' as const,
    normalBalance: 'DEBIT' as const,
    restriction: null,
    parentId: 'coa-1100',
    isPosting: true,
    isSystem: false,
    isActive: true,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
  },
  {
    id: 'coa-5101',
    code: '5101',
    name: 'Beban ATK',
    type: 'EXPENSE' as const,
    normalBalance: 'DEBIT' as const,
    restriction: 'UNRESTRICTED' as const,
    parentId: null,
    isPosting: true,
    isSystem: false,
    isActive: true,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
  },
]

const sampleCashAccounts = [
  {
    id: 'ca-1',
    code: 'KAS_TUNAI',
    name: 'Kas Tunai Bendahara',
    type: 'CASH' as const,
    bankName: null,
    accountNumber: null,
    accountHolder: null,
    coaAccountId: 'coa-1101',
    isDefault: true,
    isActive: true,
    balance: 1500000,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
  },
]

function mountAccounts() {
  return mount(AccountsView, {
    global: {
      plugins: [
        [
          VueQueryPlugin,
          {
            queryClient: new QueryClient({
              defaultOptions: { queries: { retry: false } },
            }),
          },
        ],
      ],
      stubs,
    },
  })
}

describe('AccountsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(accountsApi.listAccounts).mockResolvedValue(sampleAccounts)
    vi.mocked(accountsApi.listCashAccounts).mockResolvedValue(
      sampleCashAccounts,
    )
  })

  it('protects system COA accounts from deletion and structural edits', async () => {
    const wrapper = mountAccounts()
    await flushPromises()

    expect(wrapper.text()).toContain('Bagan Akun (COA)')
    expect(wrapper.text()).toContain('Kas & Bank')
    expect(wrapper.text()).toContain('1101')
    expect(wrapper.text()).toContain('Beban ATK')
    expect(
      wrapper.find('[data-testid="coa-mobile-type-filter"]').exists(),
    ).toBe(true)

    const sysCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-coa-code') === '1101')
    expect(sysCell).toBeDefined()
    expect(sysCell!.props('hideDelete')).toBe(true)

    sysCell!.vm.$emit('edit')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="account-form-dialog"]')
    expect(
      (dialog.get('input[name="code"]').element as HTMLInputElement).disabled,
    ).toBe(true)
    expect(
      (dialog.get('input[name="name"]').element as HTMLInputElement).disabled,
    ).toBe(false)
    wrapper.unmount()
  })

  it('lists cash accounts and filters unused 11xx posting ASSET COAs while keeping coaAccountId optional', async () => {
    vi.mocked(accountsApi.createCashAccount).mockResolvedValue({
      ...sampleCashAccounts[0],
      id: 'ca-2',
      code: 'BANK_BSI',
      name: 'Bank BSI',
      type: 'BANK',
      coaAccountId: 'coa-1105',
      balance: 0,
    })

    const wrapper = mountAccounts()
    await flushPromises()

    const cashTab = wrapper
      .findAll('[role="tab"]')
      .find((tab) => tab.text().includes('Kas & Bank'))
    await cashTab!.trigger('mousedown')
    await flushPromises()

    expect(wrapper.text()).toContain('Kas Tunai Bendahara')
    expect(wrapper.text()).toContain('Ya')

    await wrapper
      .get('[data-testid="add-cash-account-button"]')
      .trigger('click')
    await flushPromises()

    const cashDialog = wrapper.get('[data-testid="cash-account-form-dialog"]')
    const coaSelect = cashDialog.get('select')
    expect(coaSelect.text()).toContain('1105 - Kas Bank Cadangan')
    expect(coaSelect.text()).not.toContain('1101 - Kas Tunai Bendahara')
    expect(coaSelect.text()).not.toContain('1100 - Kas dan Bank')
    expect(coaSelect.text()).not.toContain('5101 - Beban ATK')

    await cashDialog.get('input[name="code"]').setValue('BANK_BSI')
    await cashDialog.get('input[name="name"]').setValue('Bank BSI')
    await cashDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(accountsApi.createCashAccount).toHaveBeenCalledWith(
      expect.objectContaining({
        code: 'BANK_BSI',
        name: 'Bank BSI',
        coaAccountId: null,
      }),
    )
    wrapper.unmount()
  })

  it('surfaces server 409 conflict message inside AccountFormDialog when update fails', async () => {
    vi.mocked(accountsApi.updateAccount).mockRejectedValueOnce({
      response: {
        status: 409,
        data: { message: 'Account code already exists' },
      },
    })

    const wrapper = mountAccounts()
    await flushPromises()

    const customCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-coa-code') === '5101')
    expect(customCell).toBeDefined()

    customCell!.vm.$emit('edit')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="account-form-dialog"]')
    await dialog.get('input[name="name"]').setValue('Beban ATK Baru')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(accountsApi.updateAccount).toHaveBeenCalledTimes(1)
    expect(dialog.get('[role="alert"]').text()).toContain(
      'Data tersebut sudah terdaftar atau digunakan.',
    )
    wrapper.unmount()
  })

  it('awaits account deletion with loading state and preserves alert if deletion rejects', async () => {
    vi.mocked(accountsApi.removeAccount)
      .mockResolvedValueOnce(undefined)
      .mockRejectedValueOnce(new Error('in use'))

    const wrapper = mountAccounts()
    await flushPromises()

    const customCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-coa-code') === '5101')
    expect(customCell).toBeDefined()

    const closeOk = vi.fn()
    const loadingOk = vi.fn()
    customCell!.vm.$emit('delete', {
      closeAlert: closeOk,
      setLoading: loadingOk,
    })
    await flushPromises()
    expect(accountsApi.removeAccount).toHaveBeenCalledWith('coa-5101')
    expect(loadingOk).toHaveBeenNthCalledWith(1, true)
    expect(loadingOk).toHaveBeenLastCalledWith(false)
    expect(closeOk).toHaveBeenCalledTimes(1)

    const closeErr = vi.fn()
    const loadingErr = vi.fn()
    customCell!.vm.$emit('delete', {
      closeAlert: closeErr,
      setLoading: loadingErr,
    })
    await flushPromises()
    expect(loadingErr).toHaveBeenNthCalledWith(1, true)
    expect(loadingErr).toHaveBeenLastCalledWith(false)
    expect(closeErr).not.toHaveBeenCalled()
    wrapper.unmount()
  })
})
