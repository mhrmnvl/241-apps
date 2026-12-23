import type { Directive } from 'vue'

interface DigitBindingState {
  onBeforeInput: (event: Event) => void
  onInput: () => void
}

const BINDINGS = new WeakMap<HTMLElement, DigitBindingState>()

function sanitizeValue(value: string, phone: boolean): string {
  if (phone) return value.replace(/[^\d+\s-]/g, '')
  return value.replace(/\D/g, '')
}

function resolveInput(el: HTMLElement): HTMLInputElement | null {
  if (el instanceof HTMLInputElement) return el
  return el.querySelector('input')
}

export const vDigits: Directive<HTMLElement, boolean | undefined> = {
  mounted(el, binding) {
    if (binding.value === false) return
    const input = resolveInput(el)
    if (!input) return
    const phone = Boolean(binding.modifiers.phone)

    const onBeforeInput = (event: Event) => {
      const inputEvent = event as InputEvent
      if (!inputEvent.data) return
      const cleaned = sanitizeValue(inputEvent.data, phone)
      if (cleaned === inputEvent.data) return
      inputEvent.preventDefault()
      if (!cleaned) return
      const start = input.selectionStart ?? input.value.length
      const end = input.selectionEnd ?? input.value.length
      input.value =
        input.value.slice(0, start) + cleaned + input.value.slice(end)
      const cursor = start + cleaned.length
      input.setSelectionRange(cursor, cursor)
      input.dispatchEvent(new Event('input', { bubbles: true }))
    }

    const onInput = () => {
      const cleaned = sanitizeValue(input.value, phone)
      if (cleaned === input.value) return
      input.value = cleaned
      input.dispatchEvent(new Event('input', { bubbles: true }))
    }

    input.addEventListener('beforeinput', onBeforeInput)
    input.addEventListener('input', onInput)
    BINDINGS.set(el, { onBeforeInput, onInput })
  },

  unmounted(el) {
    const state = BINDINGS.get(el)
    const input = resolveInput(el)
    if (state && input) {
      input.removeEventListener('beforeinput', state.onBeforeInput)
      input.removeEventListener('input', state.onInput)
    }
    BINDINGS.delete(el)
  },
}
