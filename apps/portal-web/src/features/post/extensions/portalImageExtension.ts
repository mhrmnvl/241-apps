import Image from '@tiptap/extension-image'

export interface PortalImageOptions {
  inline: boolean
  allowBase64: boolean
  HTMLAttributes: Record<string, string>
  resolveDisplaySrc: (src: string) => string
  subscribePreview: (listener: () => void) => () => void
}

export const PortalImage = Image.extend<PortalImageOptions>({
  addOptions() {
    return {
      inline: false,
      allowBase64: false,
      HTMLAttributes: {},
      resolveDisplaySrc: (src: string) => src,
      subscribePreview: () => () => undefined,
    }
  },

  addNodeView() {
    const resolveDisplaySrc = this.options.resolveDisplaySrc
    const subscribePreview = this.options.subscribePreview
    return ({ node }) => {
      const img = document.createElement('img')
      let currentSrc = ''

      const refreshSrc = () => {
        img.src = currentSrc ? resolveDisplaySrc(currentSrc) : ''
      }

      const applyAttributes = (attrs: Record<string, unknown>) => {
        currentSrc = typeof attrs.src === 'string' ? attrs.src : ''
        refreshSrc()
        img.alt = typeof attrs.alt === 'string' ? attrs.alt : ''
        if (typeof attrs.title === 'string' && attrs.title) {
          img.title = attrs.title
        } else {
          img.removeAttribute('title')
        }
        img.className = 'my-3 max-w-full rounded-md'
      }

      applyAttributes(node.attrs)
      const unsubscribe = subscribePreview(refreshSrc)

      return {
        dom: img,
        update(updatedNode) {
          if (updatedNode.type.name !== node.type.name) return false
          applyAttributes(updatedNode.attrs)
          return true
        },
        destroy() {
          unsubscribe()
        },
      }
    }
  },
})
