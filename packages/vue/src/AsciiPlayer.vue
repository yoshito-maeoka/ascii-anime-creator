<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted, nextTick } from 'vue'
import type { AsciiAnimation, PlayerState } from '@ascii-anime/core'
import { renderFrameToHtml, loadAnimation } from '@ascii-anime/core'

export interface AsciiPlayerProps {
  src?: string
  animation?: AsciiAnimation
  autoplay?: boolean
  loop?: boolean
  speed?: number
  fontFamily?: string
  lineHeight?: number
  backgroundColor?: string
  fit?: boolean // Auto-fit to container
}

export interface AsciiPlayerEmits {
  (e: 'play'): void
  (e: 'pause'): void
  (e: 'ended'): void
  (e: 'frame', index: number): void
  (e: 'load', animation: AsciiAnimation): void
  (e: 'error', error: Error): void
}

const props = withDefaults(defineProps<AsciiPlayerProps>(), {
  autoplay: false,
  loop: true,
  speed: 1,
  fontFamily: 'ui-monospace, SFMono-Regular, "SF Mono", Menlo, Consolas, monospace',
  lineHeight: 1.0,
  backgroundColor: '#000000',
  fit: true
})

const emit = defineEmits<AsciiPlayerEmits>()

// Refs
const containerRef = ref<HTMLElement | null>(null)
const contentRef = ref<HTMLElement | null>(null)
const measureRef = ref<HTMLElement | null>(null)

// State
const animationData = ref<AsciiAnimation | null>(props.animation || null)
const currentFrameIndex = ref(0)
const isPlaying = ref(false)
const error = ref<Error | null>(null)
const fontSize = ref(12)
const containerSize = ref({ width: 0, height: 0 })

// Animation loop
let animationFrameId: number | null = null
let lastFrameTime = 0

// Computed
const currentFrame = computed(() => {
  if (!animationData.value) return null
  return animationData.value.frames[currentFrameIndex.value]
})

const frameHtml = computed(() => {
  if (!currentFrame.value) return ''
  return renderFrameToHtml(currentFrame.value)
})

const containerStyle = computed(() => ({
  fontFamily: props.fontFamily,
  fontSize: `${fontSize.value}px`,
  lineHeight: props.lineHeight,
  backgroundColor: props.backgroundColor,
  color: '#e5e5e5',
  whiteSpace: 'pre' as const,
  overflow: 'hidden',
  display: 'flex',
  alignItems: 'center',
  justifyContent: 'center',
  width: '100%',
  height: '100%'
}))

const state = computed<PlayerState>(() => ({
  isPlaying: isPlaying.value,
  currentFrame: currentFrameIndex.value,
  totalFrames: animationData.value?.frame_count || 0,
  fps: animationData.value?.fps || 10,
  speed: props.speed
}))

// Methods
function play() {
  if (!animationData.value || isPlaying.value) return

  isPlaying.value = true
  lastFrameTime = performance.now()
  emit('play')
  scheduleNextFrame()
}

function pause() {
  isPlaying.value = false
  if (animationFrameId) {
    cancelAnimationFrame(animationFrameId)
    animationFrameId = null
  }
  emit('pause')
}

function stop() {
  pause()
  currentFrameIndex.value = 0
}

function seek(frameIndex: number) {
  if (!animationData.value) return
  currentFrameIndex.value = Math.max(0, Math.min(frameIndex, animationData.value.frame_count - 1))
  emit('frame', currentFrameIndex.value)
}

function seekProgress(progress: number) {
  if (!animationData.value) return
  const frame = Math.floor(progress * (animationData.value.frame_count - 1))
  seek(frame)
}

function scheduleNextFrame() {
  if (!animationData.value || !isPlaying.value) return

  animationFrameId = requestAnimationFrame((now) => {
    const elapsed = now - lastFrameTime
    const frameDuration = 1000 / (animationData.value!.fps * props.speed)

    if (elapsed >= frameDuration) {
      lastFrameTime = now
      advanceFrame()
    }

    if (isPlaying.value) {
      scheduleNextFrame()
    }
  })
}

function advanceFrame() {
  if (!animationData.value) return

  const nextFrame = currentFrameIndex.value + 1

  if (nextFrame >= animationData.value.frame_count) {
    if (props.loop) {
      currentFrameIndex.value = 0
    } else {
      pause()
      emit('ended')
      return
    }
  } else {
    currentFrameIndex.value = nextFrame
  }

  emit('frame', currentFrameIndex.value)
}

// Measure actual character dimensions for the current font
function measureCharacterSize(testFontSize: number): { width: number; height: number } {
  if (!measureRef.value) return { width: testFontSize * 0.6, height: testFontSize }

  const el = measureRef.value
  el.style.fontSize = `${testFontSize}px`
  el.style.fontFamily = props.fontFamily
  el.style.lineHeight = String(props.lineHeight)
  el.textContent = 'M' // Use 'M' as a reference character

  const rect = el.getBoundingClientRect()
  return { width: rect.width, height: rect.height }
}

// Calculate optimal font size to fit content
function calculateFontSize() {
  if (!animationData.value || !containerRef.value || !props.fit) return

  const container = containerRef.value
  const rect = container.getBoundingClientRect()
  containerSize.value = { width: rect.width, height: rect.height }

  if (rect.width === 0 || rect.height === 0) return

  const charCols = animationData.value.max_width
  const charRows = animationData.value.lines_per_frame

  // Measure character size at a reference font size
  const testSize = 100
  const charSize = measureCharacterSize(testSize)
  const charAspect = charSize.width / testSize

  // Calculate font size to fit width
  const fontByWidth = rect.width / (charCols * charAspect)

  // Calculate font size to fit height (account for line height)
  const lineHeightPixels = testSize * props.lineHeight
  const fontByHeight = rect.height / (charRows * (lineHeightPixels / testSize))

  // Use the smaller to fit both dimensions, with some padding
  const newFontSize = Math.max(4, Math.min(fontByWidth, fontByHeight) * 0.95)
  fontSize.value = Math.floor(newFontSize * 10) / 10
}

// Load animation from src
async function loadFromSrc() {
  if (!props.src) return

  try {
    error.value = null
    animationData.value = await loadAnimation(props.src)
    emit('load', animationData.value)

    await nextTick()
    calculateFontSize()

    if (props.autoplay) {
      play()
    }
  } catch (e) {
    error.value = e instanceof Error ? e : new Error(String(e))
    emit('error', error.value)
  }
}

// Handle resize
let resizeObserver: ResizeObserver | null = null

function setupResizeObserver() {
  if (!containerRef.value) return

  resizeObserver = new ResizeObserver(() => {
    calculateFontSize()
  })
  resizeObserver.observe(containerRef.value)
}

// Watchers
watch(() => props.src, loadFromSrc)
watch(() => props.animation, async (newAnim) => {
  if (newAnim) {
    animationData.value = newAnim
    currentFrameIndex.value = 0
    emit('load', newAnim)

    await nextTick()
    calculateFontSize()

    if (props.autoplay) {
      play()
    }
  }
})
watch(() => props.fit, () => {
  if (props.fit) calculateFontSize()
})
watch(() => props.fontFamily, () => {
  nextTick(calculateFontSize)
})

// Lifecycle
onMounted(() => {
  setupResizeObserver()

  if (props.src) {
    loadFromSrc()
  } else if (props.animation) {
    nextTick(() => {
      calculateFontSize()
      if (props.autoplay) {
        play()
      }
    })
  }
})

onUnmounted(() => {
  pause()
  if (resizeObserver) {
    resizeObserver.disconnect()
  }
})

// Expose methods
defineExpose({
  play,
  pause,
  stop,
  seek,
  seekProgress,
  state
})
</script>

<template>
  <div ref="containerRef" class="ascii-player" :style="containerStyle">
    <!-- Hidden element for measuring character size -->
    <span ref="measureRef" class="ascii-measure" aria-hidden="true"></span>

    <div v-if="error" class="ascii-player-error">
      Error: {{ error.message }}
    </div>
    <div v-else-if="!animationData" class="ascii-player-loading">
      Loading...
    </div>
    <div v-else ref="contentRef" class="ascii-player-content" v-html="frameHtml" />
  </div>
</template>

<style scoped>
.ascii-player {
  position: relative;
  box-sizing: border-box;
}

.ascii-measure {
  position: absolute;
  visibility: hidden;
  pointer-events: none;
  white-space: pre;
}

.ascii-player-error {
  color: #ef4444;
  padding: 16px;
  text-align: center;
}

.ascii-player-loading {
  color: #6b7280;
  padding: 16px;
  text-align: center;
}

.ascii-player-content {
  display: block;
  text-align: center;
}
</style>
