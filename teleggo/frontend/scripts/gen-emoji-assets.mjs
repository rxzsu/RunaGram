// Builds compact Apple-style emoji spritesheets + lookup map for the chat UI.
// Source: emoji-datasource-apple (64px PNGs), packed into 2048x2048 WebP sheets.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import sharp from 'sharp'

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const pkgDir = path.join(root, 'node_modules', 'emoji-datasource-apple')
const data = JSON.parse(fs.readFileSync(path.join(pkgDir, 'emoji.json'), 'utf8'))
const imgDir = path.join(pkgDir, 'img', 'apple', '64')
const outDir = path.join(root, 'public', 'emoji')
fs.mkdirSync(outDir, { recursive: true })

const CELL = 64
const COLS = 32
const ROWS = 32
const PER_SHEET = COLS * ROWS

const unifiedToEmoji = (u) =>
  u
    .split('-')
    .map((h) => String.fromCodePoint(parseInt(h, 16)))
    .join('')
const normKey = (s) => s.replace(/\uFE0F/g, '')

const items = []
const seen = new Set()
function addEntry(unified, image, hasImg) {
  if (hasImg === false || !unified || !image) return
  const file = path.join(imgDir, image)
  if (!fs.existsSync(file)) return
  const key = normKey(unifiedToEmoji(unified))
  if (!key || seen.has(key)) return
  seen.add(key)
  items.push({ key, file })
}
for (const e of data) {
  addEntry(e.unified, e.image, e.has_img_apple)
  if (e.non_qualified) addEntry(e.non_qualified, e.image, e.has_img_apple)
  for (const v of Object.values(e.skin_variations || {})) {
    addEntry(v.unified, v.image, v.has_img_apple)
  }
}
console.log('emoji entries:', items.length)

const map = {}
const sheets = Math.ceil(items.length / PER_SHEET)
for (let s = 0; s < sheets; s++) {
  const slice = items.slice(s * PER_SHEET, (s + 1) * PER_SHEET)
  const composites = []
  for (let i = 0; i < slice.length; i++) {
    const col = i % COLS
    const row = Math.floor(i / COLS)
    map[slice[i].key] = [s, col, row]
    const buf = await sharp(slice[i].file)
      .resize(CELL, CELL, {
        fit: 'contain',
        background: { r: 0, g: 0, b: 0, alpha: 0 },
      })
      .png()
      .toBuffer()
    composites.push({ input: buf, left: col * CELL, top: row * CELL })
  }
  const out = path.join(outDir, `sheet-${s}.webp`)
  await sharp({
    create: {
      width: COLS * CELL,
      height: ROWS * CELL,
      channels: 4,
      background: { r: 0, g: 0, b: 0, alpha: 0 },
    },
  })
    .composite(composites)
    .webp({ quality: 82, alphaQuality: 90, effort: 4 })
    .toFile(out)
  console.log('wrote', path.basename(out), (fs.statSync(out).size / 1024).toFixed(0) + ' KB')
}
fs.writeFileSync(path.join(outDir, 'emoji-map.json'), JSON.stringify(map))
console.log('map:', (fs.statSync(path.join(outDir, 'emoji-map.json')).size / 1024).toFixed(0) + ' KB')
