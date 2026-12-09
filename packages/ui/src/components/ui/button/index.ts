import type { VariantProps } from 'class-variance-authority'
import { cva } from 'class-variance-authority'

export { default as Button } from './Button.vue'

export const buttonVariants = cva(
  'focus-visible:ring-0 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 rounded-md border border-transparent bg-clip-padding text-control leading-relaxed font-medium aria-invalid:ring-2 active:not-aria-[haspopup]:translate-y-px group/button inline-flex shrink-0 items-center justify-center whitespace-nowrap transition-all outline-none select-none disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0',
  {
    variants: {
      variant: {
        default:
          'bg-primary text-primary-foreground hover:bg-primary/80 focus-visible:bg-primary/80',
        outline:
          'border-border bg-background dark:bg-input/30 hover:bg-muted hover:text-foreground focus-visible:bg-muted focus-visible:text-foreground aria-expanded:bg-muted aria-expanded:text-foreground',
        secondary:
          'bg-secondary text-secondary-foreground hover:bg-secondary/80 focus-visible:bg-secondary/80 aria-expanded:bg-secondary aria-expanded:text-secondary-foreground',
        ghost:
          'hover:bg-muted hover:text-foreground dark:hover:bg-muted/50 aria-expanded:bg-muted aria-expanded:text-foreground focus-visible:bg-foreground/10',
        destructive:
          'bg-destructive text-white hover:bg-destructive/90 focus-visible:bg-destructive/90 dark:bg-destructive/60',
        link: 'text-primary underline-offset-4 hover:underline focus-visible:underline',
      },
      size: {
        default:
          'h-[var(--control-h-md,2rem)] gap-1 px-2 text-control leading-relaxed has-data-[icon=inline-end]:pr-1.5 has-data-[icon=inline-start]:pl-1.5 [&_svg:not([class*=size-])]:size-[var(--icon-control,0.875rem)]',
        xs: 'h-[var(--control-h-xs,1.25rem)] gap-1 rounded-sm px-2 text-xs has-data-[icon=inline-end]:pr-1.5 has-data-[icon=inline-start]:pl-1.5 [&_svg:not([class*=size-])]:size-2.5',
        sm: 'h-[var(--control-h-sm,1.5rem)] gap-1 px-2 text-control leading-relaxed has-data-[icon=inline-end]:pr-1.5 has-data-[icon=inline-start]:pl-1.5 [&_svg:not([class*=size-])]:size-3',
        lg: 'h-[var(--control-h-lg,2.25rem)] gap-1 px-2.5 text-control leading-relaxed has-data-[icon=inline-end]:pr-2 has-data-[icon=inline-start]:pl-2 [&_svg:not([class*=size-])]:size-4',
        icon: 'size-[var(--control-h-md,2rem)] [&_svg:not([class*=size-])]:size-[var(--icon-control,0.875rem)]',
        'icon-xs':
          'size-[var(--control-h-xs,1.25rem)] rounded-sm [&_svg:not([class*=size-])]:size-2.5',
        'icon-sm':
          'size-[var(--control-h-sm,1.5rem)] [&_svg:not([class*=size-])]:size-3',
        'icon-lg':
          'size-[var(--control-h-lg,2.25rem)] [&_svg:not([class*=size-])]:size-4',
      },
    },
    defaultVariants: {
      variant: 'default',
      size: 'default',
    },
  },
)
export type ButtonVariants = VariantProps<typeof buttonVariants>
