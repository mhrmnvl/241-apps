import Image from '@tiptap/extension-image'

export interface PortalImageOptions {
  inline: boolean
  allowBase64: boolean
  HTMLAttributes: Record<string, string>
  resolveDisplaySrc: (src: string) => string
}

export const PortalImage = Image.extend<PortalImageOptions>({
  addOptions() {
    return {
      inline: false,
      allowBase64: false,
      HTMLAttributes: {},
      resolveDisplaySrc: (src: string) => src,
    }
  },

  addNodeView() {
    const resolveDisplaySrc = this.options.resolveDisplaySrc
    return ({ node }) => {
      const img = document.createElement('img')
      const applyAttributes = (attrs: Record<string, unknown>) => {
        const rawSrc = typeof attrs.src === 'string' ? attrs.src : ''
        img.src = rawSrc ? resolveDisplaySrc(rawSrc) : ''
        img.alt = typeof attrs.alt === 'string' ? attrs.alt : ''
        if (typeof attrs.title === 'string' && attrs.title) {
          img.title = attrs.title
        } else {
          img.removeAttribute('title')
        }
        img.className = 'my-3 max-w-full rounded-md'
      }

      applyAttributes(node.attrs)

      return {
        dom: img,
        update(updatedNode) {
          if (updatedNode.type.name !== node.type.name) return false
          applyAttributes(updatedNode.attrs)
          return true
        },
      }
    }
  },
})
