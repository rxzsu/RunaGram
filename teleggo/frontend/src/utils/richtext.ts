import { ref } from 'vue'

// KaTeX (~260 KB + fonts) is loaded on first use instead of at startup: most
// chats never contain a formula. renderLatex reads katexVersion so the message
// that triggered the load re-renders with real math once the chunk arrives.
type KatexInstance = typeof import('katex')['default']
let katexMod: KatexInstance | null = null
let katexPromise: Promise<void> | null = null
export const katexVersion = ref(0)

export function ensureKatex(): Promise<void> {
  if (katexMod) return Promise.resolve()
  if (!katexPromise) {
    katexPromise = import('katex')
      .then((mod) => {
        katexMod = mod.default
        katexVersion.value += 1
      })
      .catch(() => {
        katexPromise = null
      })
  }
  return katexPromise
}

export function escapeHtml(value: string): string {
  return value
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;')
}

function safeUrl(url: string): string | null {
  const trimmed = url.trim()
  if (/^(https?:|tg:|mailto:|tel:)/i.test(trimmed)) return escapeHtml(trimmed)
  if (/^[\w.-]+\.[a-z]{2,}(\/\S*)?$/i.test(trimmed)) return escapeHtml('https://' + trimmed)
  return null
}

export function renderLatex(expression: string, displayMode = false): string {
  void katexVersion.value
  const katex = katexMod
  if (!katex) {
    void ensureKatex()
    // Placeholder that hydrateLatex() upgrades in place once KaTeX arrives,
    // so messages mapped before the chunk loaded still get real math.
    const src = escapeHtml(expression ?? '')
    return `<span class="rt-math-pending" data-latex="${src}" data-display="${displayMode ? '1' : '0'}">${src}</span>`
  }
  try {
    return katex.renderToString(expression ?? '', { throwOnError: false, displayMode, trust: false })
  } catch {
    return `<code>${escapeHtml(expression ?? '')}</code>`
  }
}

// Replaces pending math placeholders inside rendered message HTML with KaTeX
// markup. Safe to call repeatedly; it is a no-op until KaTeX has loaded.
export function hydrateLatex(root: HTMLElement | null | undefined): void {
  if (!root || !katexMod) return
  const katex = katexMod
  root.querySelectorAll<HTMLElement>('[data-latex]').forEach((el) => {
    const expression = el.dataset.latex ?? ''
    const displayMode = el.dataset.display === '1'
    try {
      el.outerHTML = katex.renderToString(expression, {
        throwOnError: false,
        displayMode,
        trust: false,
      })
    } catch {
      // Keep the plain placeholder text on unexpected KaTeX failures.
    }
  })
}

function entityTag(entity: any): { open: string; close: string } | null {
  const type = entity?.type?.['@type']
  switch (type) {
    case 'textEntityTypeBold': return { open: '<strong>', close: '</strong>' }
    case 'textEntityTypeItalic': return { open: '<em>', close: '</em>' }
    case 'textEntityTypeUnderline': return { open: '<u>', close: '</u>' }
    case 'textEntityTypeStrikethrough': return { open: '<s>', close: '</s>' }
    case 'textEntityTypeSpoiler': return { open: '<span class="rt-spoiler">', close: '</span>' }
    case 'textEntityTypeCode': return { open: '<code>', close: '</code>' }
    case 'textEntityTypePre': return { open: '<pre><code>', close: '</code></pre>' }
    case 'textEntityTypePreCode': return { open: `<pre><code class="language-${escapeHtml(entity.type.language || '')}">`, close: '</code></pre>' }
    case 'textEntityTypeBlockQuote':
    case 'textEntityTypeExpandableBlockQuote': return { open: '<blockquote>', close: '</blockquote>' }
    case 'textEntityTypeCustomEmoji': return null
    default: return null
  }
}

function entityLink(entity: any, segment: string): string | null {
  const type = entity?.type?.['@type']
  const href = (() => {
    switch (type) {
      case 'textEntityTypeUrl': return safeUrl(segment)
      case 'textEntityTypeTextUrl': return safeUrl(entity.type.url || '')
      case 'textEntityTypeEmailAddress': return `mailto:${escapeHtml(segment)}`
      case 'textEntityTypePhoneNumber': return `tel:${escapeHtml(segment.replace(/[^\d+]/g, ''))}`
      case 'textEntityTypeMention': return `https://t.me/${escapeHtml(segment.replace(/^@/, ''))}`
      case 'textEntityTypeHashtag': return `https://t.me/hashtag/${escapeHtml(segment.replace(/^#/, ''))}`
      case 'textEntityTypeBotCommand': return `https://t.me/?start=${escapeHtml(segment.replace(/^\//, '').split(' ')[0])}`
      case 'textEntityTypeMentionName': return null
      default: return null
    }
  })()
  if (!href) return null
  return `<a href="${href}" target="_blank" rel="noopener noreferrer">${escapeHtml(segment)}</a>`
}

// Inline placeholder for a Telegram custom / animated emoji. The message HTML
// is built before the sticker files are known, so the emoji is rendered as its
// fallback character first and upgraded to an image/video/TGS animation once
// the asset URL arrives (see utils/customEmoji.ts).
export function emojiSpan(customEmojiId: string | number, fallback: string, big = false): string {
  const id = escapeHtml(String(customEmojiId ?? ''))
  const cls = big ? 'rt-emoji rt-emoji-big' : 'rt-emoji'
  return `<span class="${cls}" data-emoji-id="${id}">${escapeHtml(fallback || '')}</span>`
}

export type CustomEmojiKind = 'image' | 'video' | 'tgs'

export interface CustomEmojiAsset {
  url: string
  kind: CustomEmojiKind
}

// Matches the placeholder produced by emojiSpan().
const EMOJI_SPAN_RE =
  /<span class="rt-emoji([^"]*)" data-emoji-id="([^"]+)">([\s\S]*?)<\/span>/g

// Swaps placeholder spans for the real sticker asset when its file is already
// downloaded. Unknown ids keep their plain emoji character, so a message never
// renders empty while the sticker is still loading.
export function resolveEmojiHtml(
  html: string,
  assets: Record<string, CustomEmojiAsset | undefined>
): string {
  if (!html || html.indexOf('data-emoji-id=') === -1) return html
  return html.replace(
    EMOJI_SPAN_RE,
    (whole, extraClass: string, id: string, fallback: string) => {
      const asset = assets[id]
      if (!asset?.url) return whole
      const big = extraClass.includes('rt-emoji-big')
      const cls = big ? 'rt-emoji rt-emoji-big' : 'rt-emoji'
      if (asset.kind === 'video') {
        return `<span class="${cls}"><video src="${asset.url}" autoplay loop muted playsinline></video></span>`
      }
      if (asset.kind === 'tgs') {
        return `<span class="${cls} rt-emoji-tgs" data-tgs-src="${asset.url}">${fallback}</span>`
      }
      const alt = fallback.replace(/"/g, '&quot;')
      return `<span class="${cls}"><img src="${asset.url}" alt="${alt}" draggable="false"></span>`
    }
  )
}

export function collectCustomEmojiIds(html: string | undefined): string[] {
  if (!html || html.indexOf('data-emoji-id=') === -1) return []
  const ids: string[] = []
  const re = /data-emoji-id="([^"]+)"/g
  let match: RegExpExecArray | null
  while ((match = re.exec(html)) !== null) {
    if (!ids.includes(match[1])) ids.push(match[1])
  }
  return ids
}

export function formatTextHtml(text: string, entities?: any[]): string {
  const source = text ?? ''
  if (!Array.isArray(entities) || entities.length === 0) return escapeHtml(source)

  const points = new Set<number>([0, source.length])
  for (const entity of entities) {
    const start = Math.max(0, Math.min(source.length, entity.offset ?? 0))
    const end = Math.max(start, Math.min(source.length, start + (entity.length ?? 0)))
    points.add(start)
    points.add(end)
  }
  const offsets = [...points].sort((a, b) => a - b)
  let html = ''
  for (let i = 0; i < offsets.length - 1; i++) {
    const start = offsets[i]
    const end = offsets[i + 1]
    if (end <= start) continue
    const segment = source.slice(start, end)
    const active = entities.filter(
      (e) => (e.offset ?? 0) <= start && (e.offset ?? 0) + (e.length ?? 0) >= end
    )
    const emojiEntity = active.find(
      (e) => e?.type?.['@type'] === 'textEntityTypeCustomEmoji'
    )
    let rendered: string
    if (emojiEntity) {
      rendered = emojiSpan(emojiEntity.type.custom_emoji_id, segment)
    } else {
      const linkEntity = active.find((e) => entityLink(e, segment))
      rendered = linkEntity ? entityLink(linkEntity, segment)! : escapeHtml(segment)
    }
    const wrappers = active
      .map(entityTag)
      .filter((tag): tag is { open: string; close: string } => tag !== null)
      .sort((a, b) => a.open.length - b.open.length)
    for (const tag of wrappers) rendered = tag.open + rendered + tag.close
    html += rendered
  }
  return html
}

export function renderRichText(node: any): string {
  if (!node) return ''
  const type = node['@type']
  const child = () => renderRichText(node.text)
  switch (type) {
    case 'richTextPlain': return escapeHtml(node.text || '')
    case 'richTextBold': return `<strong>${child()}</strong>`
    case 'richTextItalic': return `<em>${child()}</em>`
    case 'richTextUnderline': return `<u>${child()}</u>`
    case 'richTextStrikethrough': return `<s>${child()}</s>`
    case 'richTextSpoiler': return `<span class="rt-spoiler">${child()}</span>`
    case 'richTextMarked': return `<mark>${child()}</mark>`
    case 'richTextSubscript': return `<sub>${child()}</sub>`
    case 'richTextSuperscript': return `<sup>${child()}</sup>`
    case 'richTextFixed': return `<code>${child()}</code>`
    case 'richTextDateTime':
    case 'richTextMentionName':
    case 'richTextReference':
    case 'richTextAnchor':
    case 'richTextButton': return child()
    case 'richTextDiff': return `${child()}<del>${renderRichText(node.old_text)}</del>`
    case 'richTextCustomEmoji': return emojiSpan(node.custom_emoji_id, node.alternative_text || '')
    case 'richTextIcon': return ''
    case 'richTextMathematicalExpression': return renderLatex(node.expression || '')
    case 'richTextMention': return `<a href="https://t.me/${escapeHtml((node.username || '').replace(/^@/, ''))}">${child()}</a>`
    case 'richTextHashtag': return `<a href="https://t.me/hashtag/${escapeHtml(node.hashtag || '')}">${child()}</a>`
    case 'richTextUrl': return `<a href="${safeUrl(node.url || '') ?? '#'}" target="_blank" rel="noopener noreferrer">${child()}</a>`
    case 'richTextEmailAddress': return `<a href="mailto:${escapeHtml(node.email_address || '')}">${child()}</a>`
    case 'richTextPhoneNumber': return `<a href="tel:${escapeHtml((node.phone_number || '').replace(/[^\d+]/g, ''))}">${child()}</a>`
    case 'richTextReferenceLink':
    case 'richTextAnchorLink': return `<a href="${safeUrl(node.url || '') ?? '#'}">${child()}</a>`
    case 'richTexts': return (node.texts as any[] | undefined)?.map(renderRichText).join('') || ''
    default: return child()
  }
}

function blockList(items: any[]): string {
  const rendered = items.map((item) => {
    const label = item.label ? `<span class="rt-list-label">${escapeHtml(item.label)}</span>` : ''
    return `<li>${label}${renderRichBlocks(item.blocks || [])}</li>`
  }).join('')
  return `<ul>${rendered}</ul>`
}

export function renderRichBlocks(blocks: any[] | undefined): string {
  if (!Array.isArray(blocks)) return ''
  return blocks.map((block) => {
    switch (block['@type']) {
      case 'pageBlockParagraph': return `<p>${renderRichText(block.text)}</p>`
      case 'pageBlockPreformatted': return `<pre><code class="language-${escapeHtml(block.language || '')}">${renderRichText(block.text)}</code></pre>`
      case 'pageBlockMathematicalExpression': return `<div class="rt-math-block">${renderLatex(block.expression || '', true)}</div>`
      case 'pageBlockTitle': return `<h2>${renderRichText(block.title)}</h2>`
      case 'pageBlockSubtitle': return `<h3>${renderRichText(block.subtitle)}</h3>`
      case 'pageBlockHeader': return `<h3>${renderRichText(block.header)}</h3>`
      case 'pageBlockSubheader': return `<h4>${renderRichText(block.subheader)}</h4>`
      case 'pageBlockSectionHeading': return `<h4>${renderRichText(block.text)}</h4>`
      case 'pageBlockKicker': return `<p class="rt-muted">${renderRichText(block.kicker)}</p>`
      case 'pageBlockFooter': return `<p class="rt-muted">${renderRichText(block.footer)}</p>`
      case 'pageBlockDivider': return '<hr />'
      case 'pageBlockBlockQuote':
      case 'pageBlockExpandableBlockQuote': return `<blockquote>${renderRichBlocks(block.blocks)}${renderRichText(block.credit)}</blockquote>`
      case 'pageBlockPullQuote': return `<blockquote>${renderRichText(block.text)}${renderRichText(block.credit)}</blockquote>`
      case 'pageBlockList': return blockList(block.items || [])
      case 'pageBlockTable': {
        const rows = (block.cells as any[][] | undefined)?.map((row) =>
          `<tr>${(row || []).map((cell) => `<td${cell.is_header ? ' class="rt-header-cell"' : ''}>${renderRichText(cell.text)}</td>`).join('')}</tr>`
        ).join('') || ''
        return `<table><tbody>${rows}</tbody></table>`
      }
      case 'pageBlockCover': return renderRichBlocks([block.cover])
      default: {
        const caption = block.caption?.text
        return caption ? `<p>${renderRichText(caption)}</p>` : ''
      }
    }
  }).join('')
}

export function richMessagePlainText(message: any): string {
  return collectRichBlocks(message?.blocks).replace(/\s+/g, ' ').trim()
}

function collectRichRichText(node: any): string {
  if (!node) return ''
  switch (node['@type']) {
    case 'richTextPlain': return node.text || ''
    case 'richTextCustomEmoji': return node.alternative_text || ''
    case 'richTextMathematicalExpression': return node.expression || ''
    case 'richTexts': return (node.texts as any[] | undefined)?.map(collectRichRichText).join('') || ''
    default: return collectRichRichText(node.text)
  }
}

function collectRichBlocks(blocks: any[] | undefined): string {
  if (!Array.isArray(blocks)) return ''
  return blocks.map((block) => {
    if (block['@type'] === 'pageBlockMathematicalExpression') return block.expression || ''
    if (block.text) return collectRichRichText(block.text)
    if (block.title) return collectRichRichText(block.title)
    if (block.blocks) return collectRichBlocks(block.blocks)
    if (block.items) return collectRichBlocks((block.items as any[]).flatMap((i) => i.blocks || []))
    return ''
  }).join(' ')
}
