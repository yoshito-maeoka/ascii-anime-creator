<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import { AsciiPlayer } from '@ascii-anime/vue'
import type { AsciiAnimation } from '@ascii-anime/core'

const playerRef = ref<InstanceType<typeof AsciiPlayer>>()
const animation = ref<AsciiAnimation | null>(null)
const fileInput = ref<HTMLInputElement>()
const isDragging = ref(false)
const showControls = ref(true)
const isSeeking = ref(false)

const state = computed(() => playerRef.value?.state)

const progress = computed(() => {
  if (!state.value || state.value.totalFrames === 0) return 0
  return (state.value.currentFrame / (state.value.totalFrames - 1)) * 100
})

const timeDisplay = computed(() => {
  if (!state.value || !animation.value) return '0:00 / 0:00'
  const fps = animation.value.fps || 10
  const current = state.value.currentFrame / fps
  const total = state.value.totalFrames / fps
  return `${formatTime(current)} / ${formatTime(total)}`
})

function formatTime(seconds: number): string {
  const mins = Math.floor(seconds / 60)
  const secs = Math.floor(seconds % 60)
  return `${mins}:${secs.toString().padStart(2, '0')}`
}

function togglePlay() {
  if (state.value?.isPlaying) {
    playerRef.value?.pause()
  } else {
    playerRef.value?.play()
  }
}

function stop() {
  playerRef.value?.stop()
}

function handleSeek(event: MouseEvent) {
  const target = event.currentTarget as HTMLElement
  const rect = target.getBoundingClientRect()
  const progress = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width))
  playerRef.value?.seekProgress(progress)
}

async function loadFile(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return
  await processFile(file)
}

async function processFile(file: File) {
  const text = await file.text()
  try {
    animation.value = JSON.parse(text)
  } catch (e) {
    alert('Invalid JSON file')
  }
}

function openFilePicker() {
  fileInput.value?.click()
}

function handleDragOver(event: DragEvent) {
  event.preventDefault()
  isDragging.value = true
}

function handleDragLeave() {
  isDragging.value = false
}

async function handleDrop(event: DragEvent) {
  event.preventDefault()
  isDragging.value = false

  const file = event.dataTransfer?.files[0]
  if (file && file.name.endsWith('.json')) {
    await processFile(file)
  }
}

function closeAnimation() {
  animation.value = null
}

// Auto-hide controls
let controlsTimeout: number | null = null

function showControlsTemporarily() {
  showControls.value = true
  if (controlsTimeout) clearTimeout(controlsTimeout)
  controlsTimeout = window.setTimeout(() => {
    if (state.value?.isPlaying) {
      showControls.value = false
    }
  }, 3000)
}

watch(() => state.value?.isPlaying, (isPlaying) => {
  if (!isPlaying) {
    showControls.value = true
    if (controlsTimeout) clearTimeout(controlsTimeout)
  }
})
</script>

<template>
  <div class="app" @mousemove="showControlsTemporarily">
    <!-- Upload Screen -->
    <div
      v-if="!animation"
      class="upload-screen"
      :class="{ dragging: isDragging }"
      @dragover="handleDragOver"
      @dragleave="handleDragLeave"
      @drop="handleDrop"
    >
      <div class="upload-content">
        <div class="logo">ASCII<span>ANIME</span></div>
        <p class="description">Convert videos to ASCII art animations</p>

        <div class="upload-box" @click="openFilePicker">
          <div class="upload-icon">
            <svg viewBox="0 0 24 24" width="48" height="48" fill="none" stroke="currentColor" stroke-width="1.5">
              <path d="M12 16V4m0 0l-4 4m4-4l4 4" stroke-linecap="round" stroke-linejoin="round"/>
              <path d="M20 21H4" stroke-linecap="round"/>
            </svg>
          </div>
          <p>Drop JSON file here or click to browse</p>
        </div>

        <input
          ref="fileInput"
          type="file"
          accept=".json"
          style="display: none"
          @change="loadFile"
        />

        <div class="cli-hint">
          <code>ascii-anime convert -i video.mp4 -o output.json</code>
        </div>
      </div>
    </div>

    <!-- Player Screen -->
    <div v-else class="player-screen">
      <AsciiPlayer
        ref="playerRef"
        :animation="animation"
        :autoplay="true"
        :loop="true"
        :speed="1"
        :line-height="1.0"
        :fit="true"
        background-color="#000"
        class="player"
      />

      <!-- Controls Overlay -->
      <div class="controls-overlay" :class="{ visible: showControls }">
        <!-- Top Bar -->
        <div class="top-bar">
          <button class="icon-btn close-btn" @click="closeAnimation" title="Close">
            <svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M18 6L6 18M6 6l12 12" stroke-linecap="round"/>
            </svg>
          </button>
          <div class="source-info" v-if="animation">{{ animation.source }}</div>
        </div>

        <!-- Bottom Controls -->
        <div class="bottom-bar">
          <!-- Progress Bar -->
          <div class="progress-bar" @click="handleSeek">
            <div class="progress-track">
              <div class="progress-fill" :style="{ width: `${progress}%` }"></div>
            </div>
          </div>

          <!-- Control Buttons -->
          <div class="control-row">
            <div class="control-left">
              <button class="icon-btn play-btn" @click="togglePlay">
                <svg v-if="state?.isPlaying" viewBox="0 0 24 24" width="24" height="24" fill="currentColor">
                  <rect x="6" y="5" width="4" height="14" rx="1"/>
                  <rect x="14" y="5" width="4" height="14" rx="1"/>
                </svg>
                <svg v-else viewBox="0 0 24 24" width="24" height="24" fill="currentColor">
                  <path d="M6 4l15 8-15 8V4z"/>
                </svg>
              </button>
              <button class="icon-btn" @click="stop" title="Stop">
                <svg viewBox="0 0 24 24" width="20" height="20" fill="currentColor">
                  <rect x="6" y="6" width="12" height="12" rx="1"/>
                </svg>
              </button>
              <span class="time-display">{{ timeDisplay }}</span>
            </div>

            <div class="control-right">
              <span class="frame-info" v-if="state">
                {{ state.currentFrame + 1 }} / {{ state.totalFrames }}
              </span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style>
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

html, body {
  height: 100%;
  width: 100%;
  overflow: hidden;
  background: #000;
  color: #e5e5e5;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
}

#app {
  height: 100%;
  width: 100%;
}
</style>

<style scoped>
.app {
  height: 100vh;
  width: 100vw;
  display: flex;
  flex-direction: column;
  background: #000;
}

/* Upload Screen */
.upload-screen {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 20px;
  transition: background 0.2s;
}

.upload-screen.dragging {
  background: rgba(147, 51, 234, 0.1);
}

.upload-content {
  text-align: center;
  max-width: 500px;
  width: 100%;
}

.logo {
  font-size: 2.5rem;
  font-weight: 700;
  letter-spacing: -0.02em;
  margin-bottom: 8px;
}

.logo span {
  color: #9333ea;
}

.description {
  color: #6b7280;
  margin-bottom: 40px;
}

.upload-box {
  border: 2px dashed #333;
  border-radius: 12px;
  padding: 48px 24px;
  cursor: pointer;
  transition: all 0.2s;
}

.upload-box:hover {
  border-color: #9333ea;
  background: rgba(147, 51, 234, 0.05);
}

.upload-icon {
  color: #6b7280;
  margin-bottom: 16px;
}

.upload-box p {
  color: #9ca3af;
  font-size: 14px;
}

.cli-hint {
  margin-top: 32px;
}

.cli-hint code {
  display: inline-block;
  background: #1f1f1f;
  padding: 12px 20px;
  border-radius: 8px;
  font-size: 13px;
  color: #9333ea;
  font-family: 'SF Mono', Menlo, monospace;
}

/* Player Screen */
.player-screen {
  flex: 1;
  position: relative;
  display: flex;
  overflow: hidden;
}

.player {
  flex: 1;
  width: 100%;
  height: 100%;
}

/* Controls Overlay */
.controls-overlay {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  pointer-events: none;
  opacity: 0;
  transition: opacity 0.3s;
}

.controls-overlay.visible {
  opacity: 1;
}

.controls-overlay > * {
  pointer-events: auto;
}

.top-bar {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 16px 20px;
  background: linear-gradient(to bottom, rgba(0,0,0,0.7), transparent);
}

.source-info {
  font-size: 14px;
  color: #9ca3af;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.bottom-bar {
  padding: 16px 20px 24px;
  background: linear-gradient(to top, rgba(0,0,0,0.8), transparent);
}

.progress-bar {
  height: 20px;
  display: flex;
  align-items: center;
  cursor: pointer;
  margin-bottom: 12px;
}

.progress-track {
  flex: 1;
  height: 4px;
  background: rgba(255,255,255,0.2);
  border-radius: 2px;
  overflow: hidden;
  transition: height 0.1s;
}

.progress-bar:hover .progress-track {
  height: 6px;
}

.progress-fill {
  height: 100%;
  background: #9333ea;
  border-radius: 2px;
  transition: width 0.1s;
}

.control-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.control-left,
.control-right {
  display: flex;
  align-items: center;
  gap: 12px;
}

.icon-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  border: none;
  background: rgba(255,255,255,0.1);
  color: #fff;
  border-radius: 50%;
  cursor: pointer;
  transition: all 0.2s;
}

.icon-btn:hover {
  background: rgba(255,255,255,0.2);
}

.play-btn {
  width: 48px;
  height: 48px;
  background: #9333ea;
}

.play-btn:hover {
  background: #7c22ce;
}

.close-btn {
  width: 36px;
  height: 36px;
}

.time-display {
  font-size: 13px;
  color: #9ca3af;
  font-variant-numeric: tabular-nums;
}

.frame-info {
  font-size: 13px;
  color: #6b7280;
  font-variant-numeric: tabular-nums;
}

/* Responsive: Mobile Layout (<1024px) */
@media (max-width: 1023px) {
  .logo {
    font-size: 2rem;
  }

  .upload-box {
    padding: 32px 16px;
  }

  .cli-hint code {
    font-size: 11px;
    padding: 10px 14px;
  }

  .top-bar {
    padding: 12px 16px;
  }

  .bottom-bar {
    padding: 12px 16px 20px;
  }

  .source-info {
    font-size: 12px;
  }

  .icon-btn {
    width: 36px;
    height: 36px;
  }

  .play-btn {
    width: 44px;
    height: 44px;
  }

  .time-display,
  .frame-info {
    font-size: 12px;
  }
}

/* Very small screens */
@media (max-width: 480px) {
  .upload-content {
    padding: 0 16px;
  }

  .logo {
    font-size: 1.5rem;
  }

  .description {
    font-size: 14px;
    margin-bottom: 24px;
  }

  .cli-hint {
    display: none;
  }

  .frame-info {
    display: none;
  }
}
</style>
