// Auto-generated from td_api.tl — do not edit manually
// Run: bun scripts/gen_tdlib.ts
import { TeleggoService } from '../../bindings/teleggo'

// 1139 TDLib functions from td_api.tl
type TdlibMethod = (params?: Record<string, any>) => Promise<any>

const methods = new Map<string, TdlibMethod>()

export const tdlib = new Proxy({} as Record<string, TdlibMethod>, {
  get(_target, prop) {
    if (typeof prop !== 'string') return undefined
    let fn = methods.get(prop)
    if (!fn) {
      fn = (params?: Record<string, any>) =>
        TeleggoService.SendRaw(JSON.stringify({ '@type': prop, ...(params ?? {}) }))
      methods.set(prop, fn)
    }
    return fn
  },
})
