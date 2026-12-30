// @vitest-environment happy-dom
import { expect, it, vi } from 'vitest'
import { revealTab } from './revealTab'

it('brings the pressed tab into view, and ignores a press beside the tabs', () => {
  document.body.innerHTML =
    '<div><button class="marker-tab"><span>Seni</span></button></div>'
  const bar = document.querySelector('div')!
  const scroll = vi.fn()
  document.querySelector('button')!.scrollIntoView = scroll
  bar.addEventListener('click', revealTab)

  bar.click()
  expect(scroll).not.toHaveBeenCalled()
  document.querySelector('span')!.click()
  expect(scroll).toHaveBeenCalledOnce()
})
