<template>
  <!-- 隐藏态：只显示一条彩色边 -->
  <div v-if="snapState === 'hidden'" class="snap-strip" @mouseenter="expandToCompact">
  </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'

const emit = defineEmits(['state-change'])

const snapState = ref('full') // 'hidden' | 'compact' | 'full'
const SNAP_THRESHOLD = 20
const WIDTH_HIDDEN = 8
const WIDTH_COMPACT = 320
const WIDTH_FULL = 600

let checkInterval = null

async function expandToCompact() {
  await setSnapState('compact')
}

async function setSnapState(state) {
  snapState.value = state
  const appWindow = getCurrentWindow()
  let width
  switch (state) {
    case 'hidden': width = WIDTH_HIDDEN; break
    case 'compact': width = WIDTH_COMPACT; break
    case 'full': width = WIDTH_FULL; break
  }
  await invoke('set_window_size', { width, height: await getWindowHeight() })
  emit('state-change', state)
}

async function getWindowHeight() {
  const appWindow = getCurrentWindow()
  const size = await appWindow.innerSize()
  const scale = await appWindow.scaleFactor()
  return size.height / scale
}

async function checkEdgeSnap() {
  try {
    const appWindow = getCurrentWindow()
    const pos = await appWindow.outerPosition()
    const scale = await appWindow.scaleFactor()
    const x = pos.x / scale
    const [screenW] = await invoke('get_screen_size')

    const nearLeft = x <= SNAP_THRESHOLD
    const nearRight = x + (await getCurrentWidth()) >= screenW - SNAP_THRESHOLD

    if (nearLeft || nearRight) {
      if (snapState.value === 'full') {
        // 吸附到边缘，先进入compact
        await setSnapState('compact')
        if (nearLeft) {
          await invoke('set_window_position', { x: 0, y: pos.y / scale })
        }
      }
    }
  } catch (e) {
    // 忽略
  }
}

async function getCurrentWidth() {
  const appWindow = getCurrentWindow()
  const size = await appWindow.innerSize()
  const scale = await appWindow.scaleFactor()
  return size.width / scale
}

// 双击切换 compact/full
async function toggleMode() {
  if (snapState.value === 'compact') {
    await setSnapState('full')
  } else if (snapState.value === 'full') {
    await setSnapState('compact')
  } else {
    await setSnapState('compact')
  }
}

onMounted(() => {
  checkInterval = setInterval(checkEdgeSnap, 500)
})

onUnmounted(() => {
  if (checkInterval) clearInterval(checkInterval)
})

defineExpose({ expandToCompact, setSnapState, toggleMode, snapState })
</script>

<style scoped>
.snap-strip {
  width: 8px;
  height: 100vh;
  background: linear-gradient(to right, rgba(100, 150, 255, 0.6), rgba(100, 150, 255, 0.1));
  cursor: pointer;
  transition: width 0.3s cubic-bezier(0.4, 0, 0.2, 1);
}
.snap-strip:hover {
  background: linear-gradient(to right, rgba(100, 150, 255, 0.8), rgba(100, 150, 255, 0.3));
}
</style>
