import { readFileSync, writeFileSync, mkdirSync } from 'fs'
import { join } from 'path'

const tlPath = join(import.meta.dir, 'td_api.tl')
const outDir = join(import.meta.dir, '..', 'frontend', 'src', 'tdlib')
mkdirSync(outDir, { recursive: true })

const raw = readFileSync(tlPath, 'utf-8')
const lines = raw.split(/\r?\n/)

let inFunctions = false
const methods: { name: string; params: { name: string; type: string }[]; ret: string }[] = []

function mapType(tlType: string): string {
  const t = tlType.replace(/^#/, '')
  if (t === 'int32' || t === 'int53' || t === 'double') return 'number'
  if (t === 'int64') return 'string | number'
  if (t === 'string' || t === 'bytes') return 'string'
  if (t === 'Bool') return 'boolean'
  if (t.startsWith('vector<')) {
    const inner = t.slice(7, -1)
    return `${mapType(inner)}[]`
  }
  return 'Record<string, any>'
}

for (const line of lines) {
  const trimmed = line.trim()
  if (!trimmed || trimmed.startsWith('//')) continue
  if (trimmed === '---functions---') {
    inFunctions = true
    continue
  }
  if (trimmed === '---types---') {
    inFunctions = false
    continue
  }
  if (!inFunctions) continue

  // Example: sendMessage chat_id:int53 message_thread_id:int53 ... = Message;
  const eqIdx = trimmed.indexOf('=')
  if (eqIdx === -1) continue
  const left = trimmed.slice(0, eqIdx).trim()
  const ret = trimmed.slice(eqIdx + 1).replace(';', '').trim()
  const parts = left.split(/\s+/)
  const name = parts[0]
  if (!name || !/^[a-zA-Z0-9_]+$/.test(name)) continue

  const params: { name: string; type: string }[] = []
  for (let i = 1; i < parts.length; i++) {
    const [pName, pType] = parts[i].split(':')
    if (pName && pType) {
      params.push({ name: pName, type: mapType(pType) })
    }
  }
  methods.push({ name, params, ret })
}

const out: string[] = [
  '// Auto-generated from td_api.tl — do not edit manually',
  "import { TeleggoService } from '../../bindings/teleggo'",
  '',
  'export const tdlib = {',
]

for (const m of methods) {
  if (m.params.length === 0) {
    out.push(`  ${m.name}: () => TeleggoService.SendRaw(JSON.stringify({ '@type': '${m.name}' })),`)
  } else {
    const fields = m.params.map((p) => `${p.name}?: ${p.type}`).join('; ')
    out.push(
      `  ${m.name}: (params: { ${fields} }) => TeleggoService.SendRaw(JSON.stringify({ '@type': '${m.name}', ...params })),`
    )
  }
}

out.push('}')
out.push('')

writeFileSync(join(outDir, 'api.ts'), out.join('\n'), 'utf-8')
console.log(`Generated ${methods.length} TDLib methods -> frontend/src/tdlib/api.ts`)
