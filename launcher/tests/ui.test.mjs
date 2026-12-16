import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { registerHooks } from 'node:module'
import test from 'node:test'
import { hdrSliderFields,
  fovSlider, fovSetting, graphicsTabFields, automaticSwitchOptions, isBinarySwitchDef, launchFields, pathsReady,
