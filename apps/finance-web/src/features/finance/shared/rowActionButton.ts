import { h, type Component } from 'vue'
import { ConfirmButton, type ActionQuestion } from '@mts241alikhlash/ui'
import { Button, type ButtonVariants } from '@mts241alikhlash/ui/button'

export function rowActionButton(options: {
  testId: string
  label: string
  icon: Component
  onClick: () => void
  variant?: ButtonVariants['variant']
  disabled?: boolean
  question?: ActionQuestion
}) {
  const looks = {
    size: 'sm' as const,
    variant: options.variant ?? 'outline',
    disabled: options.disabled,
    'data-testid': options.testId,
  }
  const content = () => [
    h(options.icon, { 'aria-hidden': 'true' }),
    options.label,
  ]
  if (!options.question) {
    const props = { ...looks, type: 'button', onClick: options.onClick }
    return h(Button, props, content)
  }
  return h(
    ConfirmButton,
    {
      ...looks,
      ...options.question,
      confirmLabel: options.label,
      onConfirm: options.onClick,
    },
    content,
  )
}
