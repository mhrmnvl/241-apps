import { onBeforeUnmount } from 'vue'

export function usePrintReport() {
  const cleanup = () => {
    document.body.classList.remove('printing-report')
    window.removeEventListener('afterprint', cleanup)
  }

  function printReport() {
    document.body.classList.add('printing-report')
    window.removeEventListener('afterprint', cleanup)
    window.addEventListener('afterprint', cleanup)
    if (typeof window.print === 'function') {
      window.print()
    } else {
      cleanup()
    }
  }

  onBeforeUnmount(cleanup)

  return { printReport }
}
