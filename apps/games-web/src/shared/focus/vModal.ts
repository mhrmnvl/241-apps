const closers = new WeakMap<HTMLElement, () => void>()

export const vModal = {
  mounted(element: HTMLElement) {
    const opener = document.activeElement
    const covered = [...(element.parentElement?.children ?? [])].filter(
      (part) => part !== element && !part.hasAttribute('inert'),
    )
    for (const part of covered) part.setAttribute('inert', '')
    element.focus()
    closers.set(element, () => {
      for (const part of covered) part.removeAttribute('inert')
      if (opener instanceof HTMLElement) opener.focus()
    })
  },
  unmounted: (element: HTMLElement) => closers.get(element)?.(),
}
