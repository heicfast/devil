import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { registerHooks } from 'node:module'
import test from 'node:test'
import { runInNewContext } from 'node:vm'
import ts from 'typescript'
import {
  upscalingTabFields, titleSwitchOff,
  launchFields, dualsenseFields, advancedEngineFields, graphicsTabFields, friendlyDescriptions, allowsNative, defaultUpscalerMode, renderDimensions, segmentedTitleControls,
  advancedGroups, runtimeHighlights, keybindGroups, sprintModeOptions, promptStyleOptions, autoCenterOptions, hdrSliderFields, autoPadLayoutControl, pathsReady,
} from '../src/controls.ts'
import { getLanguage, LAUNCHER_LANGUAGES, setLanguage, systemLocale, t } from '../src/i18n.ts'
import { PALETTE_PRESETS } from '../src/palette.ts'
import { ShaderStats } from '../src/shaderStats.ts'

// Resolve the extensionless imports that Vite normally handles.
registerHooks({
  resolve(specifier, context, next) {
    return next(specifier.startsWith('./locales/') || specifier === './i18n' ? specifier + '.ts' : specifier, context)
  },
})
const { backendText } = await import('../src/backend-text.ts')
const { esc, renderChoices, renderSwitch } = await import('../src/ui.ts')
const read = file => readFileSync(new URL(file, import.meta.url), 'utf8')
// The fork's single main.ts, parsed once for the tests below that exercise
// its exported-by-name functions through the VM.
const mainFile = ts.createSourceFile('main.ts', read('../src/main.ts'), ts.ScriptTarget.Latest, true)
const languages = LAUNCHER_LANGUAGES.map(([code]) => code).filter(code => !['en', 'auto'].includes(code))
globalThis.document = { documentElement: {} }

test('Windows display language, regional aliases and manual overrides', async () => {
  for (const [tag, expected] of [
    ['ar-SA', 'ar'], ['es_MX', 'es'], ['pt-PT', 'pt-BR'], ['zh-SG', 'zh-CN'],
    ['zh-HK', 'zh-TW'], ['zh-Hans-HK', 'zh-CN'], ['zh-Hant', 'zh-TW'], ['xx', 'en'],
  ]) assert.equal(systemLocale([tag]), expected)
  assert.equal(systemLocale(['?', 'ko-KR']), 'ko')
  assert.equal(await setLanguage('auto', 'ar-EG'), 'auto')
  assert.deepEqual(document.documentElement, { lang: 'ar', dir: 'rtl' })
  assert.match(t('Play'), /\p{Script=Arabic}/u)
  assert.match(t('Missing: {0}', 'abc.ini'), /\u2068abc.ini\u2069/)
  await setLanguage('en', 'ar-EG')
  assert.deepEqual(document.documentElement, { lang: 'en', dir: 'ltr' })
  assert.equal(t('Play'), 'Play')
  await Promise.all([setLanguage('fr', null), setLanguage('de', null)])
  assert.equal(getLanguage(), 'de')
  assert.equal(t('toString'), 'toString')
})

test('Game Default labels only the upscaler and preserves the saved off value', () => {
  const button = key => segmentedTitleControls[key].find(option => option.value === 'off')
  assert.equal(button('upscaler').label, 'Game Default (TAAU)')
  assert.equal(button('reflex').label, 'Off')
  assert.equal(renderDimensions('series-s', 'default', 'native', button('upscaler').value, true), '')
})

test('Series S native mode matches supported DLSS output sizes', () => {
  for (const mode of ['dlss', 'default']) {
    for (const size of ['default', '1280x720', '1280x800', '1664x936', '1680x1050', '1920x1080', '1920x1200', '2560x1440']) assert.ok(allowsNative('series-s', size, mode, true))
    for (const size of ['2560x1600', '3440x1440', '3840x2160', '3840x2400', 'unknown']) assert.ok(!allowsNative('series-s', size, mode, true))
  }
  for (const mode of ['off']) assert.ok(!allowsNative('series-s', '1280x720', mode, true))
  assert.ok(!allowsNative('series-s', '1280x720', 'default', false))
  assert.ok(allowsNative('series-x', '3840x2160', 'dlss', true))
})

test('DLSS preview follows the output resolution on both profiles', () => {
  for (const profile of ['series-s', 'series-x']) {
    for (const [mode, size] of Object.entries({
      native: '1920×1080', 'ultra quality': '1472×832', quality: '1280×720',
      balanced: '1120×624', performance: '960×544', 'ultra performance': '640×368',
    })) assert.equal(renderDimensions(profile, '1920x1080', mode, 'dlss', true), size)
  }
  assert.equal(renderDimensions('series-s', '3440x1440', 'balanced', 'dlss', true), '2000×832')
  assert.equal(renderDimensions('series-s', '3440x1440', 'native', 'dlss', true), '2288×960')
  assert.equal(renderDimensions('series-x', '3440x1440', 'native', 'dlss', true), '3440×1440')
  assert.equal(renderDimensions('series-x', '3440x1440', 'performance', 'dlss', true), '1728×720')
  assert.equal(renderDimensions('series-s', '2560x1440', 'balanced', 'dlss', true), '1488×832')
  assert.equal(renderDimensions('series-s', 'default', 'native', 'default', true), '1920×1080')
  assert.equal(renderDimensions('series-s', '2560x1440', 'quality', 'dlss', true), '1712×960')
  assert.equal(renderDimensions('series-s', '3840x2160', 'native', 'dlss', true), '2560×1440')
  assert.equal(renderDimensions('series-x', 'default', 'native', 'dlss', true), '3840×2160')
  assert.equal(renderDimensions('series-s', 'default', 'performance', 'off', true), '')
})


test('Auto follows the console for all host backends while explicit Performance and TAAU stay separate', () => {
  for (const [backend, nvidia] of [['dlss', true], ['fsr', false], ['xess', false], ['default', true], ['default', false]]) {
    for (const profile of ['series-x', 'series-s', 'series-x']) {
      const seriesS = profile === 'series-s'
      const preview = (resolution, mode) => renderDimensions(profile, resolution, mode, backend, nvidia)
      for (const mode of ['default', 'auto']) {
        assert.equal(preview('default', mode), seriesS ? '1280×720' : '1920×1088')
        assert.equal(preview('1920x1080', mode), seriesS ? '1280×720' : '960×544')
        assert.equal(preview('3840x2160', mode), seriesS ? '2560×1440' : '1920×1088')
        assert.equal(renderDimensions(profile, '1920x1080', mode, 'off', nvidia), '')
      }
      assert.equal(preview('1920x1080', 'performance'), '960×544')
      assert.equal(preview('1920x1080', 'quality'), '1280×720')
      assert.equal(preview('3440x1440', 'performance'), '1728×720')
    }
  }
})

test('localized Auto selection follows profile changes without overwriting the saved choice', async () => {
  const names = ['renderUpscalerModeSelectHtml', 'displayChoice', 'choicesFor', 'nativeAvailable',
    'formatChoiceLabel', 'settingValue', 'setLaunchOptionValue', 'launchChoiceLabel']
  const functions = statements.filter(node => ts.isFunctionDeclaration(node) && names.includes(node.name?.text))
  const cases = statements.find(node => ts.isVariableStatement(node) && node.declarationList.declarations[0].name.getText() === 'TITLE_CASE')
  const launch = { console: 'series-x', resolution: '1920x1080' }
  const values = { upscaler: 'dlss' }
  let html
  const state = {
    config: { launch }, values, definitions: new Map(), pendingSettingWrites: {}, launchFields,
    t, esc, tx: (...args) => esc(t(...args)), icons: {}, getLanguage, isNvidiaGpu: () => true,
    allowsNative, defaultUpscalerMode, renderDimensions, saveConfig: async () => {},
    refreshSettingsViewPreservingFocus() { html = state.renderUpscalerModeSelectHtml('quick-upscaler-mode') },
  }
  runInNewContext(launcherScript([cases, ...functions].map(node => node.getText()).join('\n')), state)
  assert.equal(languages.length, 13)
  for (const code of ['en', ...languages]) {
    await setLanguage(code, null)
    const hint = t(friendlyDescriptions.upscaler_mode)
    if (code !== 'en') assert.notEqual(hint, friendlyDescriptions.upscaler_mode, code)
    assert.ok(hint.includes('Series S') && hint.includes('Series X'), code)
    for (const profile of ['series-x', 'series-s', 'series-x']) {
      state.setLaunchOptionValue('console', profile)
      const seriesS = profile === 'series-s'
      const label = t('Auto ({0})', t(seriesS ? 'Quality' : 'Performance'))
      const size = seriesS ? '1280×720' : '960×544'
      assert.ok(html.includes(`value="default" selected>${esc(label)} · \u2066${size}\u2069</option>`), code)
      assert.equal(values.upscaler_mode, undefined)
    }
    values.upscaler_mode = 'performance'
    state.setLaunchOptionValue('console', 'series-s')
    assert.ok(html.includes(`value="performance" selected>${esc(t('Performance'))} · \u2066960×544\u2069`), code)
    assert.equal(values.upscaler_mode, 'performance')
    delete values.upscaler_mode
    values.upscaler = 'off'
    const disabled = state.renderUpscalerModeSelectHtml('setting-upscaler_mode', true)
    assert.ok(disabled.includes('disabled') && !disabled.includes('×'), code)
    values.upscaler = 'dlss'
  }
  await setLanguage('en', null)
})

test('rendering thread choices save numeric overrides and return to Auto', async () => {
  const key = 'subrenderWorkers'
  const field = launchFields.find(f => f.key === key)
  assert.deepEqual(field.choices.map(([id]) => id), ['0', '5', '6', '7', '8'])
  const names = ['renderLaunchFieldRow', 'getFieldDimState', 'launchChoiceLabel', 'isLaunchModified',
    'handleLaunchInput', 'setLaunchOptionValue']
  const functions = statements.filter(node => ts.isFunctionDeclaration(node) && names.includes(node.name?.text))
  const config = { launch: { [key]: 0 } }
  const state = {
    config, boot: { defaultLaunch: { ...config.launch } }, launchFields, dualsenseFields, hdrSliderFields,
    getLanguage, t, esc, tx: (...args) => esc(t(...args)), icons: {}, HTMLInputElement: class {},
    isNvidiaGpu: () => false, settingValue: () => 'default', refreshSettingsViewPreservingFocus() {},
    saveConfig: async () => {},
  }
  runInNewContext(launcherScript(functions.map(node => node.getText()).join('\n')), state)
  for (const code of ['en', ...languages]) {
    await setLanguage(code, null)
    for (const value of ['5', '6', '7', '8', '0']) {
      state.handleLaunchInput({ value, reportValidity: () => true }, key)
      assert.equal(config.launch[key], Number(value))
      assert.equal(state.isLaunchModified(key), value !== '0')
      const label = t(value === '0' ? 'Auto' : value)
      assert.ok(state.renderLaunchFieldRow(field).includes(`<option value="${value}" selected>${esc(label)}</option>`), code)
    }
  }
})

test('PlayStation input uses one localized select and preserves effects while SDL is selected', async () => {
  const [input, ...effects] = dualsenseFields
  assert.equal(input, 'dsInput')
  assert.deepEqual(effects, ['dsTriggers', 'dsTriggerStrength', 'dsLightbar', 'dsHaptics'])
  const field = key => launchFields.find(f => f.key === key)
  assert.equal(field(input).control, 'select')
  assert.deepEqual(field(input).choices.map(([id]) => id), ['auto', 'native', 'sdl'])
  const main = ts.createSourceFile('main.ts', read('../src/main.ts'), ts.ScriptTarget.Latest, true)
  const names = ['renderLaunchFieldRow', 'getFieldDimState', 'launchChoiceLabel', 'isLaunchModified',
    'handleLaunchInput', 'setLaunchOptionValue']
  const functions = main.statements.filter(node => ts.isFunctionDeclaration(node) && names.includes(node.name?.text))
  const prefs = { dsTriggers: true, dsTriggerStrength: 'weak', dsLightbar: 'amber', dsHaptics: false }
  const config = { launch: { dsInput: 'auto', ...prefs } }
  const sdl = { id: 'sdl', missing: [], mismatched: [] }
  let notice
  const state = {
    config, boot: { defaultLaunch: { ...config.launch } }, launchFields, dualsenseFields, hdrSliderFields,
    getLanguage, t, esc, tx: (...args) => esc(t(...args)), icons: {}, renderSwitch,
    HTMLInputElement: class {}, isNvidiaGpu: () => false, settingValue: () => 'default',
    packages: [sdl], runtimesChecked: true, refreshSettingsViewPreservingFocus() {},
    saveConfig: async text => { notice = text },
  }
  runInNewContext(ts.transpileModule(functions.map(node => node.getText()).join('\n'), {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None },
  }).outputText, state)
  const render = key => state.renderLaunchFieldRow(field(key))
  for (const code of ['en', ...languages]) {
    await setLanguage(code, null)
    const labels = [t('Auto'), code === 'en' ? 'Native' : t('Native input'), 'SDL']
    assert.equal(new Set(labels).size, 3, code)
    for (const [value, label] of [['sdl', labels[2]], ['native', labels[1]], ['auto', labels[0]]]) {
      state.handleLaunchInput({ value, reportValidity: () => true }, input)
      assert.equal(notice, t('PlayStation input') + ': ' + label, code)
      assert.deepEqual(config.launch, { dsInput: value, ...prefs })
      const html = render(input)
      assert.match(html, /<select [^>]*data-option="dsInput">/)
      assert.ok(html.includes('<option value="' + value + '" selected>' + esc(label) + '</option>'), code)
      for (const key of effects) {
        const row = render(key)
        assert.equal(/<(?:select|input)\b[^>]* disabled>/.test(row), value === 'sdl' && key !== 'dsHaptics', code + ' ' + key)
        assert.equal(/<button\b[^>]* disabled>/.test(row), value === 'sdl' && key !== 'dsHaptics', code + ' ' + key)
      }
      if (value !== 'sdl') continue
      assert.ok(html.includes('SDL3.dll') && html.includes('USB'), code)
      for (const checked of [true, false]) {
        const target = Object.assign(new state.HTMLInputElement(), { type: 'checkbox', checked, reportValidity: () => true })
        state.handleLaunchInput(target, 'dsHaptics')
        assert.deepEqual(config.launch, { dsInput: 'sdl', ...prefs, dsHaptics: checked })
      }
      const warning = esc(t('Check SDL3.dll in Runtimes or in your custom SDL folder.'))
      assert.ok(!html.includes(warning))
      sdl.missing = ['sdl3-license.txt']
      assert.ok(!render(input).includes(warning))
      for (const property of ['missing', 'mismatched']) {
        sdl[property] = ['SDL3.dll']
        assert.ok(render(input).includes(warning), code)
        sdl[property] = []
      }
    }
  }
})

test('Graphics groups the F9 size with its switch and translates both the label and hint', async () => {
  assert.equal(graphicsTabFields.filter(key => key === 'panel_scale').length, 1)
  assert.equal(graphicsTabFields[graphicsTabFields.indexOf('perfOverlay') + 1], 'panel_scale')
  for (const code of languages) {
    const catalog = (await import('../src/locales/' + code + '.ts')).default
    assert.ok(catalog['Performance overlay size'], code)
    assert.ok(catalog[friendlyDescriptions.panel_scale]?.includes('F9'), code)
  }
})

test('Perf Alerts follows overlay size and localizes the native F11 hint and all three modes', async () => {
  const key = 'perf_alerts'
  assert.equal(graphicsTabFields[graphicsTabFields.indexOf('panel_scale') + 1], key)
  const settings = read('../../crates/larp-game/src/settings.rs')
  const [, label, about] = settings.match(/key: "perf_alerts",\s*page: Page::Picture,\s*label: "([^"]+)",\s*about: "([^"]+)"/)
  const options = segmentedTitleControls[key]
  assert.deepEqual(options.map(o => o.value), ['auto', 'always', 'off'])
  for (const code of languages) {
    await setLanguage(code, null)
    assert.notEqual(t(label), label, code)
    assert.notEqual(t(about), about, code)
    assert.ok(t(about).includes('F11'), code)
    for (const current of ['default', 'auto', 'always', 'off']) {
      const html = renderChoices('setting', key, label, current, options)
      const checked = [...html.matchAll(/data-seg-value="([^"]+)"\s+aria-checked="true"/g)]
      assert.deepEqual(checked.map(m => m[1]), [current === 'default' ? 'auto' : current], code)
    }
  }
})

test('Frame Warp and reach stay localized for the F10-facing strings and runtime catalog', async () => {
  // This fork keeps frame_warp an unmanaged [picture] experiment (F10 /
  // settings.ini, see the settings.rs contract), so there is no launcher
  // title-setting row to render. What the launcher does owe the user:
  // localized descriptions, tab ordering, and the latewarp runtime entry.
  const warp = { key: 'frame_warp', label: 'Reflex 2 Frame Warp' }
  const reach = { key: 'frame_warp_reach', label: 'Frame Warp reach' }
  assert.equal(upscalingTabFields[upscalingTabFields.indexOf(warp.key) + 1], reach.key)
  assert.equal(runtimeHighlights['dlss-latewarp'], 'RTX Reflex 2 Frame Warp')

  const names = ['renderTitleSettingRow', 'getFieldDimState', 'formatChoiceLabel']
  const functions = statements.filter(node => ts.isFunctionDeclaration(node) && names.includes(node.name?.text))
  const values = { upscaler: 'fsr', frame_generation: '2x' }
  const value = key => values[key] ?? 'default'
  const state = {
    config: { launch: {} }, isNvidiaGpu: () => true, settingValue: value, displayChoice: value,
    isTitleModified: () => false, isBinarySwitchDef: () => false, percentageKeys: new Set(),
    titleSwitchOff, segmentedTitleControls, friendlyDescriptions, hdrSliderFields, TITLE_CASE: {}, icons: {},
    t, esc, tx: (...args) => esc(t(...args)), renderSwitch,
  }
  runInNewContext(launcherScript(functions.map(node => node.getText()).join('\n')), state)
  const hint = 'Frame Warp with Frame Generation requires DLSS Frame Generation.'
  for (const code of languages) {
    await setLanguage(code, null)
    const description = t(friendlyDescriptions.frame_warp)
    assert.notEqual(description, friendlyDescriptions.frame_warp, code)
    assert.ok(description.includes('nvngx_latewarp.dll'), code)
    for (const term of ['RTX', 'DLSS', 'FSR', 'XeSS']) assert.ok(description.includes(term), code)

    const help = t(friendlyDescriptions.frame_warp_reach)
    assert.notEqual(help, friendlyDescriptions.frame_warp_reach, code)
    assert.ok(help.includes('NGX') && /1[.,]9°/.test(help), code)

    const catalog = (await import('../src/locales/' + code + '.ts')).default
    for (const text of [
      runtimeHighlights['dlss-latewarp'],
      'Reduces camera input latency on RTX cards (optional).',
      hint,
      'Frame Warp reach',
    ]) {
      assert.ok(catalog[text]?.trim(), code + ' ' + text)
    }
    // Brand-like titles may stay in English; sentences must not.
    for (const text of [
      'Reduces camera input latency on RTX cards (optional).',
      hint,
      'Frame Warp reach',
    ]) {
      assert.notEqual(t(text), text, code + ' ' + text)
    }
  }
})

test('the Play page keeps preparation results and cancellation available while the data folder needs setup', () => {
  const main = ts.createSourceFile('main.ts', read('../src/main.ts'), ts.ScriptTarget.Latest, true)
  const render = main.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === 'renderPlay')
  const state = {
    tx: esc, icons: {}, renderFactsBarInner: () => '', renderFirstRunSetup: () => 'SETUP',
    renderQuickGraphicsInner: () => 'QUICK',
  }
  runInNewContext(ts.transpileModule(render.getText(), {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None },
  }).outputText, state)
  const ok = { state: 'ok' }
  for (const dataDir of [{ state: 'missing' }, ok]) {
    const paths = { gameDir: ok, larpExe: ok, cacheDir: ok, dataDir }
    assert.equal(pathsReady('shaders', paths), true)
    state.ready = pathsReady('play', paths)
    const html = state.renderPlay()
    assert.equal(html.includes('SETUP'), !state.ready)
    assert.equal(html.includes('QUICK'), state.ready)
    for (const id of ['shader-result', 'shader-drawer', 'shader-compile-limit', 'shader-cancel']) {
      assert.equal(html.split(`id="${id}"`).length, 2, id)
    }
  }
})

test('the Prepare drawer localizes memory limits separately from progress and clears them between runs', async () => {
  const main = ts.createSourceFile('main.ts', read('../src/main.ts'), ts.ScriptTarget.Latest, true)
  const names = ['resetLiveMetrics', 'ingestLogMetrics', 'updateShaderDrawer']
  const functions = main.statements.filter(node => ts.isFunctionDeclaration(node) && names.includes(node.name?.text))
  const notice = {}, progress = {}, percent = {}
  const elements = { 'shader-drawer': {}, 'shader-compile-limit': notice, 'shader-msg': progress, 'shader-pct': percent }
  const state = { process: { active: true, kind: 'shaders' }, ShaderStats, el: id => elements[id], t, getLanguage }
  runInNewContext(ts.transpileModule(functions.map(fn => fn.getText(main)).join('\n'), {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None },
  }).outputText, state)
  state.resetLiveMetrics('shaders')
  const log = text => state.ingestLogMetrics({ source: 'stdout', text })
  log('PROGRESS 2/5')
  for (const code of languages) {
    await setLanguage(code, null)
    log('COMPILE_LIMIT commit 2')
    assert.equal(notice.hidden, false)
    assert.equal(notice.textContent, t('Windows is near its commit limit. Worker limit reduced to {0}.', 2), code)
    log('COMPILE_LIMIT ram 1')
    assert.equal(notice.textContent, t('Available RAM is low. Worker limit reduced to {0}.', 1), code)
    assert.equal(progress.textContent, t('Translating shaders · {0} / {1}', '2', '5'), code)
    assert.equal(percent.textContent, '40%')
    log('COMPILE_LIMIT none 0')
    assert.equal(notice.hidden, true)
    assert.equal(notice.textContent, '')
  }
  log('COMPILE_LIMIT ram 2')
  state.process.active = false
  state.updateShaderDrawer()
  assert.equal(notice.textContent, '')
  state.resetLiveMetrics('shaders')
  state.process.active = true
  state.updateShaderDrawer()
  assert.equal(notice.hidden, true)
  await setLanguage('en', null)
})

test('shader preparation modes are available in Advanced and use translated labels', async () => {
  const field = launchFields.find(field => field.key === 'prepareMode')
  assert.equal(field.control, 'select')
  assert.deepEqual(field.choices.map(([value]) => value), ['full', 'balanced', 'fast'])
  assert.equal(advancedEngineFields.filter(key => key === field.key).length, 1)
  for (const code of languages) {
    const catalog = (await import('../src/locales/' + code + '.ts')).default
    const labels = field.choices.map(([, label]) => catalog[label])
    assert.ok(labels.every(label => label?.trim()), code)
    assert.equal(new Set(labels).size, 3, code)
    assert.ok(catalog['Balanced requires a newer vodka.exe. Update or choose Fast or Full.']?.includes('vodka.exe'), code)
  }
})

test('segmented controls translate visible labels without changing stored values', async () => {
  const groups = [
    ...Object.entries(segmentedTitleControls).map(([key, options]) => ['setting', key, options]),
    ...launchFields.filter(f => f.control === 'segmented').map(f =>
      ['option', f.key, f.choices.map(([value, label]) => ({ value, label }))]),
    ['kb-prompts', 'prompts', promptStyleOptions],
    ['kb-autocenter', 'vehicleAutoCenter', autoCenterOptions],
    ['kb-sprint', 'sprintMode', sprintModeOptions],
  ]
  for (const code of languages) {
    await setLanguage(code, null)
    const catalog = (await import('../src/locales/' + code + '.ts')).default
    for (const [kind, key, options] of groups) {
      const html = renderChoices(kind, key, key, options[0].value, options)
      const attr = kind.startsWith('kb-') ? kind : 'seg-value'
      for (const { value, label } of options) {
        assert.ok(html.includes('data-' + attr + '="' + esc(value) + '"'), code + ' ' + key + ' ' + value)
        assert.ok(html.includes('>' + esc(catalog[label] ?? label) + '</button>'), code + ' ' + key + ' ' + label)
      }
    }
  }
})

test('DLSS choices preserve model letters, precision and sparsity in every language', async () => {
  const technical = label => (label.match(/(?<!\p{L})(?:[A-Z]|FP16|INT8|2:4)(?!\p{L})/gu) ?? []).sort()
  for (const code of languages) {
    await setLanguage(code, null)
    for (const key of ['dlssInt8', 'dlssPreset']) {
      const { choices } = launchFields.find(field => field.key === key)
      for (const [, label] of choices) assert.deepEqual(technical(t(label)), technical(label), code + ' ' + label)
    }
  }
})

// Run just the launcher's formatter with an identity translator. This gives us
// the exact catalog keys used in save notices and search, including numeric
// prefixes such as "1 level down", without booting the launcher.
function titleChoiceLabels(main, settings) {
  const declarations = main.statements.filter(node =>
    (ts.isVariableStatement(node) && node.declarationList.declarations.some(d => d.name.getText() === 'TITLE_CASE')) ||
    (ts.isFunctionDeclaration(node) && node.name?.text === 'formatChoiceLabel'))
  const source = declarations.map(node => node.getText()).join('\n') + '\nformatChoiceLabel'
  const format = runInNewContext(ts.transpileModule(source, {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None },
  }).outputText, { t: text => text })
  return [...settings.matchAll(/\bc\(\s*"([^"]+)",/g)].map(([, value]) => format(value))
}

function requiredMessages() {
  const required = new Set([...advancedGroups, ...Object.values(runtimeHighlights)])
  const stats = new ShaderStats()
  required.add(stats.label)
  stats.compatibility = true
  required.add(stats.label)
  for (const { actions } of keybindGroups) for (const { pad } of actions) required.add(pad)
  for (const { name } of PALETTE_PRESETS) required.add(name)
  for (const { key, choices } of launchFields) {
    for (const [value, label] of choices ?? []) {
      // Language names are autonyms. Only the system default is localized.
      if (key !== 'gameLanguage' || value === 'auto') required.add(label)
    }
  }
  const settings = read('../../crates/larp-game/src/settings.rs')
  for (const file of ['main', 'controls', 'ui', 'palette', 'backend-text', 'mods', 'shaderStats']) {
    const root = ts.createSourceFile(file + '.ts', read('../src/' + file + '.ts'), ts.ScriptTarget.Latest, true)
    if (file === 'main') for (const label of titleChoiceLabels(root, settings)) required.add(label)
    function scan(node) {
      if (ts.isStringLiteralLike(node)) {
        const p = node.parent
        const call = ts.isCallExpression(p) && (
          (['t', 'tx', 'backendText'].includes(p.expression.getText()) && p.arguments[0] === node) ||
          (['renderSwitch', 'renderChoices'].includes(p.expression.getText()) && p.arguments[2] === node) ||
          (p.expression.getText() === 'renderBindingSwitch' && p.arguments.indexOf(node) > 0)
        )
        // Status fields reach backendText later, including conditional path details.
        const expr = ts.isConditionalExpression(p) && p.condition !== node ? p : node
        const prop = expr.parent
        const field = ts.isPropertyAssignment(prop) && prop.initializer === expr &&
          (/^(label|shortLabel|help|description|placeholder|title|offHint|tagline|message|detail)$/.test(prop.name.getText()) ||
            ['TITLE_CASE', 'friendlyDescriptions'].includes(prop.parent.parent.name?.getText()))
        const pathError = ts.isBinaryExpression(p) && p.operatorToken.kind === ts.SyntaxKind.QuestionQuestionToken &&
          p.right === node && ts.isPropertyAccessExpression(p.left) && p.left.name.text === 'reason'
        if (call || field || pathError || (file === 'backend-text' && ts.isArrayLiteralExpression(p))) required.add(node.text)
      }
      ts.forEachChild(node, scan)
    }
    scan(root)
  }
  for (const match of settings.matchAll(/(?:label: |untested\("[^"]+", )"([^"]+)"/g)) required.add(match[1])
  for (const match of read('../src-tauri/src/runtimes.rs').matchAll(/detail: "([^"]+)"/g)) required.add(match[1])
  // Native diagnostics and status messages that reach the UI without a frontend literal.
  const nativeSources = ['main', 'process', 'runtimes', 'pcsetup', 'save_import']
    .map(name => read('../src-tauri/src/' + name + '.rs')).join('\n')
  for (const message of [
    "The driver's shader heap is raised for vodka.exe (fewer 0x887A0005 device resets).",
    "Missing shader-replace folder next to vodka.exe. Extract the full vodka-win64.zip archive (including shader-replace) into one folder.",
    "Downloading official archive",
    "Verifying archive files",
    "Installing verified files",
    "Another launcher operation is in progress",
    "Stop the current operation before importing saves.",
    "Choose a save folder separate from the current VODKA saves.",
    "Backup already exists. Please retry the import.",
    "AMD shader compiler crashed (0xC0000005). Update your Radeon driver. If it happens again, share launcher.log.",
    "Crash (0xC0000005 in AMD shader compiler): Update your AMD Radeon driver, try Series S, and share launcher.log if the crash repeats.",
  ]) {
    assert.ok(nativeSources.includes(JSON.stringify(message)), 'Native message changed: ' + message)
    required.add(message)
  }
  const processSource = read('../src-tauri/src/process.rs')
  for (const [, message] of processSource.matchAll(/output\.message\("([^"]+)"\)/g)) required.add(message)
  // Completion notices also arrive over IPC, assembled from the process kind.
  const completion = processSource.match(/let message = if active\.cancelled\b(.*?)output\.note\(&message\)/s)[1]
  for (const [, message] of completion.matchAll(/"([^"]+)"\.into\(\)/g)) required.add(message)
  const finished = completion.match(/format!\("([^"]+)", kind\.label\(\)\)/)[1]
  const kindLabels = processSource.match(/fn label\(self\).*?match self \{([^}]+)}/s)[1]
  for (const [, label] of kindLabels.matchAll(/Self::\w+ => "([^"]+)"/g)) required.add(finished.replace('{}', label))
  const brands = /^(?:Xbox|PlayStation|DLSS|XeSS|FSR|RCAS|CAS|NVIDIA Reflex|VODKA|HDR10|Series [XS]|USB|LS\+RS|[LR][SBT]|[A-Z]|MB|GB|MiB|GiB|vodka\.exe)$/
  return [...required].filter(key => /[a-z]/i.test(key) && !brands.test(key))
}

test('startup recovery renders localized notices and opens only the relevant destination', async () => {
  const main = ts.createSourceFile('main.ts', read('../src/main.ts'), ts.ScriptTarget.Latest, true)
  const names = [
    'refineFailureNotice', 'setNotice', 'renderNotice', 'runAction', 'selectTab', 'refreshRuntimes',
    'pickPath', 'wireEvents', 'createLogRowElement', 'formatPlainLog',
  ]
  const functions = main.statements.filter(node => ts.isFunctionDeclaration(node) && names.includes(node.name?.text))
  const calls = []
  const canvas = { scrollTop: 800 }
  let reveals = 0
  const host = {
    classList: { toggle() {} },
    scrollIntoView({ block }) { assert.equal(block, 'nearest'); reveals++; canvas.scrollTop = 0 },
  }
  const handlers = {}, capture = {}
  class Element {
    closest(selector) {
      if (selector === 'button' || selector.includes('#notice button')) return this.button
      return null
    }
  }
  const state = {
    Element, capturedButton: null, drawSettingsTabContent() {}, settingsTab: "keybinds", refreshSetup() {},
    app: { addEventListener(type, handler) { handlers[type] = handler } },
    document: {
      addEventListener(type, handler) { capture[type] = handler },
      createElement() { return { dataset: {}, append(...children) { this.children = children } } },
    },
    window: { addEventListener() {}, setInterval() {} },
    mouseButtonToToken: () => 'Mouse1', domKeyToToken: event => event.key,
    commitCapturedKey: token => calls.push(['binding', token]),
    t, esc, backendText, tx: (...args) => esc(t(...args)), icons: {}, notice: undefined,
    setupChecks: [{ fix: true }], isBulkSetupFix: () => true,
    config: { paths: { gameDir: 'F:/old', larpExe: 'F:/vodka.exe' } },
    pathFields: [{ key: 'gameDir', label: 'Game Folder' }], updateInstalling: false, updateRevision: 0,
    tab: 'Play', capturingBind: {}, runtimeBusy: false, runtimeRequest: 0, renderPane() {},
    el(id) {
      if (id === 'notice') return host
      if (id === 'canvas') return canvas
      if (id === 'package-agility') return { scrollIntoView: () => calls.push(id) }
      if (id.startsWith('tab-')) return { focus: () => calls.push(id) }
    },
    async invoke(command) { calls.push(command); return [] },
    async open(options) {
      assert.equal(options.directory, true)
      assert.equal(options.defaultPath, 'F:/old')
      calls.push('picker')
      return state.selection
    },
    async changePath(key, path) { calls.push([key, path]) },
  }
  runInNewContext(ts.transpileModule(functions.map(node => node.getText()).join('\n'), {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None },
  }).outputText, state)
  const show = startupError => {
    const { text, actions } = state.refineFailureNotice({ startupError, message: 'original diagnostic' })
    state.setNotice(text, true, actions)
    assert.equal(actions.length, 2)
    assert.equal(actions[0].primary, true)
    assert.equal(actions[1].action, 'open-logs')
    assert.notEqual(backendText(text), text)
    assert.ok(host.innerHTML.includes(esc(backendText(text))))
    for (const { label } of actions) assert.ok(host.innerHTML.includes(esc(t(label))))
    return host.innerHTML.match(/class="btn sm primary" data-action="([^"]+)"/)[1]
  }
  for (const code of languages) {
    await setLanguage(code, null)
    assert.equal(show('agility'), 'notice-open-runtimes')
    assert.match(host.innerHTML, /0x887E0003/)
    assert.notEqual(t('Open Runtimes'), 'Open Runtimes')
    assert.equal(show('gameBuild'), 'notice-pick-game')
    assert.match(host.innerHTML, /game_scarlett_master\.exe/)
    const incomplete = { kind: 'shaders', message: 'Shader preparation incomplete', startupError: null }
    const empty = state.refineFailureNotice({ ...incomplete, total: 0 })
    state.setNotice(empty.text, true, empty.actions)
    assert.ok(host.innerHTML.includes(esc(t(incomplete.message))))
    assert.equal(empty.actions[0].action, 'notice-pick-game')
    assert.equal(empty.actions[1].action, 'open-logs')
    const skipped = state.refineFailureNotice({ ...incomplete, total: 2 })
    assert.equal(skipped.actions.length, 1)
    assert.equal(skipped.actions[0].action, 'open-logs')
  }
  assert.deepEqual(calls, [])
  const init = 'VODKA could not initialize Direct3D 12 ({0}). See launcher.log for details.'
  for (const code of ['en', ...languages]) {
    await setLanguage(code, null)
    for (const [startupError, expected, hex] of [
      [{ d3d12: 0x8007000E }, init, '0x8007000E'],
      [{ d3d12: 0x887A0004 }, init, '0x887A0004'],
      ['enhancedBarriers', 'VODKA requires Direct3D 12 enhanced barriers, which are unavailable on the selected GPU (0x887A0004).', '0x887A0004'],
    ]) {
      const { text, actions } = state.refineFailureNotice({ kind: 'play', startupError, message: 'Play ended with exit code 1' })
      const localized = t(expected, hex)
      if (code !== 'en') assert.notEqual(localized, expected.replace('{0}', hex))
      assert.ok(localized.includes(hex))
      assert.equal(actions.length, 1)
      assert.equal(actions[0].action, 'open-logs')
      assert.equal(actions[0].primary, true)
      canvas.scrollTop = 800
      state.setNotice(text, true, actions)
      assert.equal(canvas.scrollTop, 0)
      assert.ok(host.innerHTML.includes(esc(localized)))
      assert.ok(host.innerHTML.includes(esc(t('Open Logs Folder'))))
      await state.runAction(actions[0].action)
      assert.deepEqual(calls.splice(0), ['open_logs'])
    }
  }
  const line = { source: 'stderr', timestamp: '12:00', text: 'Error: VODKA could not initialize Direct3D 12 (0x8007000E).' }
  assert.equal(state.createLogRowElement(line).children[2].textContent, line.text)
  assert.equal(state.formatPlainLog(line), '[12:00] [stderr] ' + line.text + '\n')
  state.wireEvents()
  for (const key of [null, 'Enter', ' ']) {
    for (const failure of ['agility', 'gameBuild']) {
      state.tab = 'Settings'
      state.capturingBind = { action: 'jump', index: 0 }
      canvas.scrollTop = 800
      const previous = reveals
      const action = show(failure)
      assert.equal(canvas.scrollTop, 0)
      const before = state.notice
      canvas.scrollTop = 120
      show(failure)
      state.renderNotice()
      assert.equal(reveals, previous + 1)
      assert.equal(canvas.scrollTop, 120)
      assert.deepEqual(calls, [])
      const button = Object.assign(new Element(), { dataset: { action } })
      button.button = button
      const target = key ? button : Object.assign(new Element(), { button }) // nested label
      const event = {
        target, button: 0, detail: key ? 0 : 1, key,
        preventDefault: () => assert.fail('blocked notice action'),
        stopPropagation: () => assert.fail('swallowed notice action'),
      }
      capture[key ? 'keydown' : 'mousedown'](event)
      capture.click(event)
      await handlers.click(event)
      assert.equal(state.capturingBind, null)
      assert.equal(state.notice, before)
      if (failure === 'agility') {
        assert.equal(state.tab, 'Runtimes')
        assert.deepEqual(calls.splice(0), ['runtime_status', 'tab-Runtimes', 'package-agility'])
      } else {
        assert.deepEqual(calls.splice(0), ['picker'])
      }
    }
  }
  for (const action of ['notice-open-setup', 'notice-open-graphics']) {
    state.tab = 'Settings'
    state.settingsTab = 'keybinds'
    state.capturingBind = { action: 'jump', index: 0 }
    const button = Object.assign(new Element(), { dataset: { action } })
    button.button = button
    const event = { target: button, button: 0, detail: 1 }
    capture.mousedown(event)
    capture.click(event)
    await handlers.click(event)
    capture.mousedown({ target: new Element(), button: 0, preventDefault: () => assert.fail('hidden capture') })
    assert.equal(state.capturingBind, null)
    assert.deepEqual(calls.splice(0), action === 'notice-open-setup' ? ['tab-Setup'] : [])
  }
  state.selection = 'F:/supported'
  await state.runAction(show('gameBuild'))
  await state.runAction(state.notice.actions[1].action)
  assert.deepEqual(calls, ['picker', ['gameDir', 'F:/supported'], 'open_logs'])
  for (const message of [
    'Play ended with exit code 1', 'internal VODKA error: 0x887E0003', 'D3D12 XDXR Error:',
    'title said: ' + line.text, 'Error: VODKA requires Direct3D 12 enhanced barriers (0x887A0004).',
  ]) {
    const result = state.refineFailureNotice({ message, startupError: null })
    assert.equal(result.text, message)
    assert.ok(result.actions.every(a => !['notice-open-runtimes', 'notice-pick-game'].includes(a.action)))
  }
})

test('GPU removal preserves the verified reason and reserves memory advice for VRAM', async () => {
  const main = ts.createSourceFile('main.ts', read('../src/main.ts'), ts.ScriptTarget.Latest, true)
  const refine = main.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === 'refineFailureNotice')
  const state = {