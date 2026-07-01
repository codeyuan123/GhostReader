<template>
  <transition name="toolbar">
    <div v-show="visible" class="toolbar">
      <button class="tb-btn" @click="$emit('open')" title="打开PDF (Ctrl+O)">📂</button>
      <div class="tb-separator"></div>
      <button class="tb-btn" @click="$emit('prev')" title="上一页">◀</button>
      <span class="tb-page">{{ currentPage }} / {{ totalPages }}</span>
      <button class="tb-btn" @click="$emit('next')" title="下一页">▶</button>
      <div class="tb-separator"></div>
      <button class="tb-btn" @click="$emit('zoom-out')" title="缩小">➖</button>
      <span class="tb-zoom">{{ Math.round(zoom * 100) }}%</span>
      <button class="tb-btn" @click="$emit('zoom-in')" title="放大">➕</button>
      <div class="tb-separator"></div>
      <div class="tb-slider-group">
        <span class="tb-label">透明阈值</span>
        <input type="range" :min="200" :max="255" :value="threshold"
          @input="$emit('update:threshold', +$event.target.value)" class="tb-slider" />
      </div>
      <div class="tb-slider-group">
        <span class="tb-label">窗口透明</span>
        <input type="range" :min="30" :max="100" :value="Math.round(opacity * 100)"
          @input="$emit('update:opacity', +$event.target.value / 100)" class="tb-slider" />
      </div>
      <div class="tb-separator"></div>
      <button class="tb-btn" :class="{ active: alwaysOnTop }" @click="$emit('toggle-top')"
        title="置顶">📌</button>
    </div>
  </transition>
</template>

<script setup>
defineProps({
  visible: Boolean,
  currentPage: Number,
  totalPages: Number,
  zoom: Number,
  threshold: Number,
  opacity: Number,
  alwaysOnTop: Boolean,
})
defineEmits([
  'open', 'prev', 'next', 'zoom-in', 'zoom-out',
  'update:threshold', 'update:opacity', 'toggle-top',
])
</script>

<style scoped>
.toolbar {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 4px 8px;
  background: rgba(20, 20, 30, 0.75);
  backdrop-filter: blur(8px);
  border-radius: 0 0 8px 8px;
  margin: 0 auto;
  max-width: 100%;
  flex-wrap: wrap;
}

.tb-btn {
  background: none;
  border: none;
  color: #ccc;
  font-size: 14px;
  cursor: pointer;
  padding: 4px 6px;
  border-radius: 4px;
  transition: background 0.15s;
}
.tb-btn:hover {
  background: rgba(255,255,255,0.15);
}
.tb-btn.active {
  background: rgba(100,150,255,0.3);
}

.tb-separator {
  width: 1px;
  height: 16px;
  background: rgba(255,255,255,0.15);
  margin: 0 4px;
}

.tb-page, .tb-zoom {
  font-size: 11px;
  color: #aaa;
  min-width: 36px;
  text-align: center;
}

.tb-slider-group {
  display: flex;
  align-items: center;
  gap: 4px;
}
.tb-label {
  font-size: 10px;
  color: #888;
  white-space: nowrap;
}
.tb-slider {
  width: 60px;
  height: 3px;
  -webkit-appearance: none;
  appearance: none;
  background: rgba(255,255,255,0.2);
  border-radius: 2px;
  outline: none;
}
.tb-slider::-webkit-slider-thumb {
  -webkit-appearance: none;
  width: 10px;
  height: 10px;
  border-radius: 50%;
  background: #6496ff;
  cursor: pointer;
}
</style>
