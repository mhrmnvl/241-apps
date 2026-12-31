import type { DOMWrapper, VueWrapper } from '@vue/test-utils'

export function buttonNamed(
  parent: Pick<VueWrapper, 'findAll'> | Pick<DOMWrapper<Element>, 'findAll'>,
  name: string,
) {
  const found = parent
    .findAll('button, a')
    .find(
      (item) => item.text() === name || item.attributes('aria-label') === name,
    )
  if (!found) throw new Error(`No button ${name}`)
  return found
}
