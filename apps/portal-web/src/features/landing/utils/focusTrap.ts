const FOCUSABLE_SELECTOR = [
  'a[href]',
  'button:not([disabled])',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ')

export function getFocusableElements(container: HTMLElement): HTMLElement[] {
  return Array.from(
    container.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR),
  ).filter(
    (el) =>
      !el.hasAttribute('hidden') &&
      el.getAttribute('aria-hidden') !== 'true' &&
      el.closest('[hidden], [aria-hidden="true"]') === null,
  )
}

export function trapFocus(
  container: HTMLElement | null,
  event: KeyboardEvent,
): void {
  if (event.key !== 'Tab' || !container) return

  const focusables = getFocusableElements(container)
  if (focusables.length === 0) {
    event.preventDefault()
    return
  }

  const first = focusables[0]
  const last = focusables[focusables.length - 1]
  const active = document.activeElement

  if (event.shiftKey) {
    if (
      active === first ||
      !(active instanceof Node) ||
      !container.contains(active)
    ) {
      event.preventDefault()
      last.focus()
    }
    return
  }

  if (
    active === last ||
    !(active instanceof Node) ||
    !container.contains(active)
  ) {
    event.preventDefault()
    first.focus()
  }
}
