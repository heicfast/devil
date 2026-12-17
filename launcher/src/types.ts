export type Values = Record<string, string>
export type Language =
  | 'auto'
  | 'ar'
  | 'en'
  | 'zh-CN'
  | 'zh-TW'
  | 'es'
  | 'pt-BR'
  | 'fr'
  | 'de'
  | 'ru'
  | 'it'
  | 'pl'
  | 'tr'
  | 'ko'
export type Tab = 'Play' | 'Setup' | 'Settings' | 'Mods' | 'Runtimes' | 'Console'
export type ProcessKind = 'play' | 'shaders' | 'profile'
export type SettingsTab = 'graphics' | 'upscaling' | 'keybinds' | 'game' | 'advanced'
export type SprintMode = 'click' | 'hold' | 'tap' | 'holda'
export type PromptStyle = 'auto' | 'keys' | 'xbox' | 'playstation'
export type AutoCenterMode = 'auto' | 'off' | 'on'
export type LogFilter = 'all' | 'game' | 'shaders'
export type PresetId = 'ember' | 'obsidian' | 'paper' | 'zinc' | 'chalk' | 'ink'
export type BackendPresetId = 'ember' | 'obsidian' | 'paper' | 'zinc' | 'chalk'

export interface Paths {
  gameDir: string
  larpExe: string
  dataDir: string
  cacheDir: string
  bindings: string
  shaderReplace: string
  modsDir: string
}

export interface LaunchOptions {
  console: string
  resolution: string
  skipIntro: boolean
  streamBudget: number | null
  cardBudget: number | null
  keptMipsMb: number | null
  ultimateEdition: boolean
  viceCityPack: boolean
  dlssPreset: string
  dlssInt8: string
  rt: string
  mipBias: number | null
  subrenderWorkers: number
  lazyPipelines: boolean
  vram8gb: boolean
  prepareMode: 'full' | 'balanced' | 'fast'
  perfOverlay: boolean
  hidePipelineBanner: boolean
  autoMinimize: boolean
  gameLanguage: string
  ultrawide: boolean
  disableNativeMods: boolean
  allowTearing: boolean
  vsync: boolean
  asyncCompute: boolean
  weatherFix: boolean
  rainFix: boolean
  gpuCrashDiagnostics: string
  dsInput: 'auto' | 'native' | 'sdl'
  dsTriggers: boolean
  dsTriggerStrength: string
  dsLightbar: string
  dsHaptics: boolean
  dstorageCacheGb: number | null
  useMfgUnlocker: boolean
  mfgUnlocker: string
}

export interface Theme {
  preset: string
  colors: Values
}

export interface Config {
  paths: Paths
  launch: LaunchOptions
  theme: Theme
  language: Language
}

export interface Definition {
  key: string
  label: string
  description: string
  choices: string[]
  defaultDetail: string | null
  advanced: boolean
  launchOnly: boolean
}

export interface Bootstrap {
  appVersion: string
  systemLanguage: string | null
  config: Config
  configPath: string
  defaultLaunch: LaunchOptions
  singleKeyActions: string[]
  definitions: Definition[]
  notice: string | null
}

export interface UpdateInfo {
  currentVersion: string
  latestVersion: string
  updateAvailable: boolean
  releaseName: string
  releaseUrl: string
  notes: string
  assetUrl: string | null
  assetSize: number | null
  checksumsUrl: string | null
  source?: string
}

export interface UpdateProgress {
  stage: string
  message: string
  bytes: number
  total: number | null
}

export interface Hardware {
  arch: 'turing' | 'ampere' | 'ada' | 'blackwell' | 'rdna2' | 'rdna3' | 'rdna4' | 'arc' | 'unknown'
  gpu: string | null
  vendorId: number | null
  vramBytes: number | null
  /** The legacy driver label of the preferred adapter (`572.42`), when the backend reports it. */
  driver?: string
  driverVersion?: string
  additionalAdapters?: { gpu: string, vramBytes: number, driverVersion?: string }[]
  logicalCores: number
  cpuBrand: string | null
  hybrid: HybridCores | null
  avx2: boolean
  os: string
}

/** A hybrid Intel part's cores, from the launcher's CPUID reader. */
export interface HybridCores {
  pCores: number
  pThreads: number
  eCores: number
  eThreads: number
}

export interface ProcessStatus {
  kind: ProcessKind
  active: boolean
  message: string
  done: number | null
  total: number | null
  failed: boolean
  cancelled: boolean
  startupError: 'agility' | 'gameBuild' | 'enhancedBarriers' | { d3d12: number } | null
}

export interface LogLine {
  source: string
  text: string
}

export interface StoredLogLine extends LogLine {
  category: 'game' | 'shaders'
  timestamp: string
}

export interface Package {
  id: string
  title: string
  detail: string
  folder: string
  status: 'Verified' | 'Installed' | 'Missing'
  missing: string[]
  mismatched: string[]
}

export interface RuntimeProgress {
  id: string
  message: string
  bytes: number
  total: number | null
}

export interface PathCheckState {
  state: 'ok' | 'missing' | 'optional' | 'error'
  detail: string
}

export interface LiveTelemetry {
  startedAt: number | null
  fps: number | null
  frameMs: number | null
  hasIntervalTotal?: boolean
}

export interface Bindings {
  /** bindings.ini `Enabled`; false when the user turned VODKA's mouse & keyboard off (e.g. for TrueKeys). Not editable in the UI, only round-tripped. */
  enabled: boolean
  sensitivity: number
  nativeAim: boolean
  aimSensitivity: number
  invertY: boolean
  menuMouse: boolean
  prompts: PromptStyle
  keyboardDriving: boolean
  vehicleAutoCenter: AutoCenterMode
  nativeActions: boolean
  autoPadLayout: boolean
  wheelWeaponSwitch: boolean
  sprintMode: SprintMode
  keys: Record<string, string[]>
}

export interface BindingsPayload {
  source: { path: string; digest: string | null }
  bindings: Bindings | null
  error: string | null
}

/** One step of the backend's ordered trim ladder (key + the value it suggests). */
export interface TrimAction {
  key: string
  value: string
}

/** Why a segment is flagged: a locale template plus its `{0}`… parameters. */
export interface FitReason {
  key: string
  params: string[]
}

export interface FitSegment {
  id: string
  labelKey: string
  gb: number
  kind: string
}

/** The backend's estimate of the current configuration's VRAM use. */
export interface ConfigFit {
  verdict: 'fits' | 'tight' | 'over'
  estimatedGb: number
  budgetGb: number
  totalVramGb: number
  arch: string
  segments: FitSegment[]
  flaggedControls: string[]
  reasons: FitReason[]
  trimActions: TrimAction[]
}

export interface SetupCheck {
  id: string
  title: string
  status: 'ok' | 'warn' | 'bad' | 'info'
  detail: string
  fix?: string | null
  admin: boolean
  reboot: boolean
  /** The id pc_fix takes, when not the check's own id. */
  action?: string | null
}

export interface SaveSource {
  dataDir: string
  label: string
  slots: number
  newest: number
}
