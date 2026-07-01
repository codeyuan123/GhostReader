<template>
  <div class="pdf-viewer" ref="container">
    <!-- 无PDF时显示打开提示 -->
    <div v-if="!pdfDoc" class="empty-state" @click="openFile">
      <div class="empty-icon">📄</div>
      <div class="empty-text">点击或按 Ctrl+O 打开PDF</div>
    </div>

    <!-- PDF渲染区 -->
    <div v-else class="pdf-canvas-wrapper">
      <canvas ref="pdfCanvas"></canvas>
    </div>

    <!-- 紧凑模式底部翻页 -->
    <div v-if="pdfDoc && isCompact" class="compact-controls">
      <button class="page-btn" @click="prevPage">◀</button>
      <span class="page-info">{{ currentPage }} / {{ totalPages }}</span>
      <button class="page-btn" @click="nextPage">▶</button>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted, watch, nextTick } from 'vue'
import * as pdfjsLib from 'pdfjs-dist'

pdfjsLib.GlobalWorkerOptions.workerSrc = new URL(
  'pdfjs-dist/build/pdf.worker.mjs',
  import.meta.url
).toString()

const emit = defineEmits(['page-change', 'loaded'])
const props = defineProps({
  threshold: { type: Number, default: 240 },
  isCompact: { type: Boolean, default: false },
  zoom: { type: Number, default: 1.0 },
})

const container = ref(null)
const pdfCanvas = ref(null)
const pdfDoc = ref(null)
const currentPage = ref(1)
const totalPages = ref(0)
const rendering = ref(false)

// 页面缓存
const pageCache = new Map()

function makeCacheKey(page, zoom, threshold) {
  return `${page}_${zoom.toFixed(2)}_${threshold}`
}

// 透明化处理
function processTransparency(imageData, threshold) {
  const data = imageData.data
  for (let i = 0; i < data.length; i += 4) {
    const r = data[i]
    const g = data[i + 1]
    const b = data[i + 2]
    const brightness = (r + g + b) / 3
    if (brightness > threshold) {
      // 背景像素 → 完全透明
      data[i + 3] = 0
    }
    // 非背景像素保持原样（保留文字和图片）
  }
  return imageData
}

async function renderPage(pageNum) {
  if (!pdfDoc.value || rendering.value) return
  rendering.value = true

  try {
    const cacheKey = makeCacheKey(pageNum, props.zoom, props.threshold)

    // 检查缓存
    if (pageCache.has(cacheKey)) {
      const cached = pageCache.get(cacheKey)
      const canvas = pdfCanvas.value
      const ctx = canvas.getContext('2d')
      canvas.width = cached.width
      canvas.height = cached.height
      ctx.putImageData(cached, 0, 0)
      rendering.value = false
      return
    }

    const page = await pdfDoc.value.getPage(pageNum)
    const viewport = page.getViewport({ scale: props.zoom * 1.5 })

    const canvas = pdfCanvas.value
    const ctx = canvas.getContext('2d')

    // 先渲染到离屏canvas
    const offscreen = document.createElement('canvas')
    offscreen.width = viewport.width
    offscreen.height = viewport.height
    const offCtx = offscreen.getContext('2d')

    await page.render({
      canvasContext: offCtx,
      viewport: viewport,
    }).promise

    // 透明化处理
    const imageData = offCtx.getImageData(0, 0, offscreen.width, offscreen.height)
    const processed = processTransparency(imageData, props.threshold)

    // 缓存
    pageCache.set(cacheKey, {
      data: new Uint8ClampedArray(processed.data),
      width: processed.width,
      height: processed.height,
    })

    // 限制缓存大小
    if (pageCache.size > 20) {
      const firstKey = pageCache.keys().next().value
      pageCache.delete(firstKey)
    }

    // 渲染到可见canvas
    canvas.width = viewport.width
    canvas.height = viewport.height
    ctx.clearRect(0, 0, canvas.width, canvas.height)
    ctx.putImageData(processed, 0, 0)

    emit('page-change', { page: pageNum, total: totalPages.value })
  } catch (e) {
    console.error('Render error:', e)
  } finally {
    rendering.value = false
  }
}

async function loadPdf(arrayBuffer) {
  // 清空缓存
  pageCache.clear()
  try {
    pdfDoc.value = await pdfjsLib.getDocument({ data: arrayBuffer }).promise
    totalPages.value = pdfDoc.value.numPages
    currentPage.value = 1
    await nextTick()
    await renderPage(1)
    emit('loaded', { total: totalPages.value })
  } catch (e) {
    console.error('PDF load error:', e)
  }
}

function nextPage() {
  if (currentPage.value < totalPages.value) {
    currentPage.value++
    renderPage(currentPage.value)
  }
}

function prevPage() {
  if (currentPage.value > 1) {
    currentPage.value--
    renderPage(currentPage.value)
  }
}

function goToPage(page) {
  if (page >= 1 && page <= totalPages.value) {
    currentPage.value = page
    renderPage(currentPage.value)
  }
}

async function openFile() {
  try {
    const { open } = await import('@tauri-apps/plugin-dialog')
    const result = await open({
      filters: [{ name: 'PDF', extensions: ['pdf'] }],
      multiple: false,
    })
    if (result) {
      // 用Tauri asset协议读取文件
      const filePath = typeof result === 'string' ? result : result.path
      const response = await fetch(`https://asset.localhost/${encodeURIComponent(filePath)}`)
      const buffer = await response.arrayBuffer()
      await loadPdf(buffer)
    }
  } catch (e) {
    console.error('Open file error:', e)
  }
}

// 阈值变化时重新渲染当前页
watch(() => props.threshold, () => {
  if (pdfDoc.value) {
    renderPage(currentPage.value)
  }
})

// 缩放变化时重新渲染
watch(() => props.zoom, () => {
  if (pdfDoc.value) {
    renderPage(currentPage.value)
  }
})

// 键盘事件
function onKeyDown(e) {
  if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') {
    e.preventDefault()
    prevPage()
  } else if (e.key === 'ArrowRight' || e.key === 'ArrowDown') {
    e.preventDefault()
    nextPage()
  }
}

// 滚轮翻页
function onWheel(e) {
  if (e.ctrlKey) return // Ctrl+滚轮是缩放，由App处理
  e.preventDefault()
  if (e.deltaY > 0) nextPage()
  else prevPage()
}

onMounted(() => {
  window.addEventListener('keydown', onKeyDown)
  container.value?.addEventListener('wheel', onWheel, { passive: false })
})

onUnmounted(() => {
  window.removeEventListener('keydown', onKeyDown)
})

defineExpose({ loadPdf, nextPage, prevPage, goToPage, openFile, currentPage, totalPages })
</script>

<style scoped>
.pdf-viewer {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  background: transparent;
}

.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  cursor: pointer;
  opacity: 0.6;
  transition: opacity 0.2s;
}
.empty-state:hover {
  opacity: 1;
}
.empty-icon {
  font-size: 48px;
}
.empty-text {
  font-size: 14px;
  color: #aaa;
}

.pdf-canvas-wrapper {
  flex: 1;
  overflow: auto;
  display: flex;
  align-items: flex-start;
  justify-content: center;
  width: 100%;
  background: transparent;
}

.pdf-canvas-wrapper canvas {
  background: transparent;
}

.compact-controls {
  position: fixed;
  bottom: 10px;
  left: 50%;
  transform: translateX(-50%);
  display: flex;
  align-items: center;
  gap: 8px;
  background: rgba(0,0,0,0.5);
  padding: 4px 12px;
  border-radius: 16px;
  backdrop-filter: blur(4px);
}

.page-btn {
  background: none;
  border: none;
  color: #ddd;
  font-size: 16px;
  cursor: pointer;
  padding: 4px 8px;
  border-radius: 4px;
}
.page-btn:hover {
  background: rgba(255,255,255,0.15);
}

.page-info {
  font-size: 12px;
  color: #aaa;
  min-width: 60px;
  text-align: center;
}
</style>
