<template>
  <div class="app-root" :style="{ opacity: windowOpacity }">
    <!-- 顶部拖拽条 -->
    <div class="drag-bar" data-tauri-drag-region @dblclick="toggleSnapMode">
      <div class="drag-handle" data-tauri-drag-region></div>
    </div>

    <!-- 工具栏（仅完整模式显示） -->
    <Toolbar
      v-if="snapState !== 'hidden' && showToolbar && snapState === 'full'"
      :visible="snapState === 'full'"
      :current-page="currentPage"
      :total-pages="totalPages"
      :zoom="zoom"
      :threshold="threshold"
      :opacity="windowOpacity"
      :always-on-top="alwaysOnTop"
      @open="openFile"
      @prev="prevPage"
      @next="nextPage"
      @zoom-in="adjustZoom(0.1)"
      @zoom-out="adjustZoom(-0.1)"
      @update:threshold="threshold = $event"
      @update:opacity="windowOpacity = $event"
      @toggle-top="toggleAlwaysOnTop"
    />

    <!-- PDF查看器 -->
    <PdfViewer
      ref="pdfViewerRef"
      :threshold="threshold"
      :is-compact="snapState === 'compact'"
      :zoom="zoom"
      @page-change="onPageChange"
      @loaded="onPdfLoaded"
    />

    <!-- 贴边控制 -->
    <SnapControl
      ref="snapControlRef"
      @state-change="onSnapStateChange"
    />
  </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import PdfViewer from './components/PdfViewer.vue'
import Toolbar from './components/Toolbar.vue'
import SnapControl from './components/SnapControl.vue'

const pdfViewerRef = ref(null)
const snapControlRef = ref(null)

const snapState = ref('full')
const showToolbar = ref(true)
const windowOpacity = ref(0.85)
const threshold = ref(240)
const zoom = ref(1.0)
const alwaysOnTop = ref(true)
const currentPage = ref(1)
const totalPages = ref(0)
let toolbarTimer = null
let isHidden = false

function onSnapStateChange(state) {
  snapState.value = state
}

async function toggleSnapMode() {
  await snapControlRef.value?.toggleMode()
}

async function openFile() {
  await pdfViewerRef.value?.openFile()
}

function prevPage() {
  pdfViewerRef.value?.prevPage()
}

function nextPage() {
  pdfViewerRef.value?.nextPage()
}

function onPageChange(e) {
  currentPage.value = e.page
  totalPages.value = e.total
}

function onPdfLoaded(e) {
  totalPages.value = e.total
}

function adjustZoom(delta) {
  zoom.value = Math.max(0.3, Math.min(3.0, zoom.value + delta))
}

async function toggleAlwaysOnTop() {
  alwaysOnTop.value = !alwaysOnTop.value
  await invoke('set_always_on_top', { onTop: alwaysOnTop.value })
}

// 老板键
async function toggleHide() {
  if (isHidden) {
    await invoke('show_window')
    isHidden = false
  } else {
    await invoke('hide_window')
    isHidden = true
  }
}

// 鼠标移动显示工具栏
function onMouseMove() {
  showToolbar.value = true
  clearTimeout(toolbarTimer)
  toolbarTimer = setTimeout(() => {
    showToolbar.value = false
  }, 3000)
}

// 全局快捷键
function onKeyDown(e) {
  if (e.ctrlKey && e.shiftKey && (e.key === 'h' || e.key === 'H')) {
    e.preventDefault()
    toggleHide()
    return
  }
  if (e.ctrlKey && e.key === 'o') {
    e.preventDefault()
    openFile()
    return
  }
  if (e.ctrlKey && e.key === 'q') {
    e.preventDefault()
    invoke('close_window')
    return
  }
  if (e.ctrlKey && e.key === 'ArrowUp') {
    e.preventDefault()
    windowOpacity.value = Math.min(1.0, windowOpacity.value + 0.05)
    return
  }
  if (e.ctrlKey && e.key === 'ArrowDown') {
    e.preventDefault()
    windowOpacity.value = Math.max(0.3, windowOpacity.value - 0.05)
    return
  }
  if (e.ctrlKey && (e.key === '=' || e.key === '+')) {
    e.preventDefault()
    adjustZoom(0.1)
    return
  }
  if (e.ctrlKey && e.key === '-') {
    e.preventDefault()
    adjustZoom(-0.1)
    return
  }
}

function onWheel(e) {
  if (e.ctrlKey) {
    e.preventDefault()
    adjustZoom(e.deltaY > 0 ? -0.1 : 0.1)
  }
}

onMounted(async () => {
  window.addEventListener('keydown', onKeyDown)
  window.addEventListener('wheel', onWheel, { passive: false })
  window.addEventListener('mousemove', onMouseMove)

  try {
    await invoke('set_always_on_top', { onTop: true })
  } catch (e) {
    console.error('Failed to set always on top:', e)
  }
})

onUnmounted(() => {
  window.removeEventListener('keydown', onKeyDown)
  window.removeEventListener('wheel', onWheel)
  window.removeEventListener('mousemove', onMouseMove)
  clearTimeout(toolbarTimer)
})
</script>

<style scoped>
.app-root {
  width: 100vw;
  height: 100vh;
  display: flex;
  flex-direction: column;
  background: transparent;
  overflow: hidden;
}

.drag-bar {
  width: 100%;
  height: 6px;
  flex-shrink: 0;
  cursor: default;
  background: transparent;
}

.drag-handle {
  width: 100%;
  height: 100%;
}
</style>
