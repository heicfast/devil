// The fit view's host boundary. This fork's launcher keeps its live state in
// main.ts, so main.ts wires its own bindings in once at startup
// (`wireFitHost`); the launcher-source VM tests strip the import and provide
// the same members on their global object instead (tests/budget.test.mjs).
import type { Config, Hardware, LaunchOptions, Values } from './types'

/** A preset's edits: launch-option fields and settings values, applied together. */
export interface PresetEdits {
  launch: Partial<LaunchOptions>
  settings: Values
}

export interface FitHost {
  readonly hardware: Hardware | undefined
  readonly hardwarePending: boolean
  readonly settingsLoaded: boolean
  readonly values: Values
  readonly pendingSettingWrites: Values
  readonly config: Config
  updateQuickGraphics(): void
  applyPreset(edits: PresetEdits, label?: string): void
  tx(source: string, ...args: (string | number)[]): string
}

let wired: FitHost | undefined

/** main.ts calls this once with live getters over its module state. */
export function wireFitHost(host: FitHost): void {
  wired = host
}

const host = (): FitHost => (wired ?? globalThis) as FitHost

// `state` and `views` keep the upstream view-module names so the
// transplanted-source tests resolve them unchanged from either side.
export const state = {
  get hardware() { return host().hardware },
  get hardwarePending() { return host().hardwarePending },
  get settingsLoaded() { return host().settingsLoaded },
  get values() { return host().values },
  get pendingSettingWrites() { return host().pendingSettingWrites },
  get config() { return host().config },
}

export const views = { updateQuickGraphics: () => host().updateQuickGraphics() }

// A const on purpose: tests/budget.test.mjs transplants the applyPreset
// *function declaration* (main.ts's) into its VM, so this indirection must not
// declare a same-named function the search would find first.
export const applyPreset = (edits: PresetEdits, label?: string): void => {
  host().applyPreset(edits, label)
}

export function tx(source: string, ...args: (string | number)[]): string {
  return host().tx(source, ...args)
}
