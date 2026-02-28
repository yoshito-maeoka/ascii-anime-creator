import {
  useState,
  useEffect,
  useRef,
  useCallback,
  forwardRef,
  useImperativeHandle,
  useMemo,
  CSSProperties
} from 'react'
import type { AsciiAnimation, PlayerState } from '@ascii-anime/core'
import { renderFrameToHtml, loadAnimation } from '@ascii-anime/core'

export interface AsciiPlayerProps {
  src?: string
  animation?: AsciiAnimation
  autoplay?: boolean
  loop?: boolean
  speed?: number
  fontFamily?: string
  fontSize?: string
  lineHeight?: number
  backgroundColor?: string
  fit?: boolean
  onPlay?: () => void
  onPause?: () => void
  onEnded?: () => void
  onFrame?: (index: number) => void
  onLoad?: (animation: AsciiAnimation) => void
  onError?: (error: Error) => void
  style?: CSSProperties
  className?: string
}

export interface AsciiPlayerRef {
  play: () => void
  pause: () => void
  stop: () => void
  seek: (frameIndex: number) => void
  seekProgress: (progress: number) => void
  state: PlayerState
}

export const AsciiPlayer = forwardRef<AsciiPlayerRef, AsciiPlayerProps>(
  (
    {
      src,
      animation: animationProp,
      autoplay = false,
      loop = true,
      speed = 1,
      fontFamily = 'ui-monospace, SFMono-Regular, "SF Mono", Menlo, Consolas, monospace',
      fontSize = '12px',
      lineHeight = 1.0,
      backgroundColor = '#000000',
      fit = true,
      onPlay,
      onPause,
      onEnded,
      onFrame,
      onLoad,
      onError,
      style,
      className
    },
    ref
  ) => {
    const [animation, setAnimation] = useState<AsciiAnimation | null>(animationProp || null)
    const [currentFrameIndex, setCurrentFrameIndex] = useState(0)
    const [isPlaying, setIsPlaying] = useState(false)
    const [error, setError] = useState<Error | null>(null)
    const [computedFontSize, setComputedFontSize] = useState(12)

    const containerRef = useRef<HTMLDivElement>(null)
    const animationFrameRef = useRef<number | null>(null)
    const lastFrameTimeRef = useRef(0)

    // Current frame
    const currentFrame = animation?.frames[currentFrameIndex]

    // Frame HTML
    const frameHtml = useMemo(() => {
      if (!currentFrame) return ''
      return renderFrameToHtml(currentFrame)
    }, [currentFrame])

    // Calculate font size to fit content
    const calculateFontSize = useCallback(() => {
      if (!animation || !containerRef.current || !fit) return

      const container = containerRef.current
      const rect = container.getBoundingClientRect()

      if (rect.width === 0 || rect.height === 0) return

      const charWidth = animation.max_width
      const charHeight = animation.lines_per_frame
      const charAspect = 0.6

      const fontByWidth = rect.width / (charWidth * charAspect)
      const fontByHeight = rect.height / (charHeight * lineHeight)

      const newFontSize = Math.max(4, Math.min(fontByWidth, fontByHeight))
      setComputedFontSize(Math.floor(newFontSize * 10) / 10)
    }, [animation, fit, lineHeight])

    // Container style
    const containerStyle: CSSProperties = useMemo(
      () => ({
        fontFamily,
        fontSize: fit ? `${computedFontSize}px` : fontSize,
        lineHeight,
        backgroundColor,
        color: '#e5e5e5',
        whiteSpace: 'pre',
        overflow: 'hidden',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        width: '100%',
        height: '100%',
        ...style
      }),
      [fontFamily, fontSize, lineHeight, backgroundColor, style, fit, computedFontSize]
    )

    // Play
    const play = useCallback(() => {
      if (!animation || isPlaying) return

      setIsPlaying(true)
      lastFrameTimeRef.current = performance.now()
      onPlay?.()
    }, [animation, isPlaying, onPlay])

    // Pause
    const pause = useCallback(() => {
      setIsPlaying(false)
      if (animationFrameRef.current) {
        cancelAnimationFrame(animationFrameRef.current)
        animationFrameRef.current = null
      }
      onPause?.()
    }, [onPause])

    // Stop
    const stop = useCallback(() => {
      pause()
      setCurrentFrameIndex(0)
    }, [pause])

    // Seek
    const seek = useCallback(
      (frameIndex: number) => {
        if (!animation) return
        const clampedIndex = Math.max(0, Math.min(frameIndex, animation.frame_count - 1))
        setCurrentFrameIndex(clampedIndex)
        onFrame?.(clampedIndex)
      },
      [animation, onFrame]
    )

    // Seek by progress (0-1)
    const seekProgress = useCallback(
      (progress: number) => {
        if (!animation) return
        const frame = Math.floor(progress * (animation.frame_count - 1))
        seek(frame)
      },
      [animation, seek]
    )

    // Animation loop
    useEffect(() => {
      if (!animation || !isPlaying) return

      const advanceFrame = () => {
        setCurrentFrameIndex((prev) => {
          const nextFrame = prev + 1

          if (nextFrame >= animation.frame_count) {
            if (loop) {
              onFrame?.(0)
              return 0
            } else {
              setIsPlaying(false)
              onEnded?.()
              return prev
            }
          }

          onFrame?.(nextFrame)
          return nextFrame
        })
      }

      const scheduleNextFrame = (now: number) => {
        const elapsed = now - lastFrameTimeRef.current
        const frameDuration = 1000 / (animation.fps * speed)

        if (elapsed >= frameDuration) {
          lastFrameTimeRef.current = now
          advanceFrame()
        }

        if (isPlaying) {
          animationFrameRef.current = requestAnimationFrame(scheduleNextFrame)
        }
      }

      animationFrameRef.current = requestAnimationFrame(scheduleNextFrame)

      return () => {
        if (animationFrameRef.current) {
          cancelAnimationFrame(animationFrameRef.current)
        }
      }
    }, [animation, isPlaying, loop, speed, onFrame, onEnded])

    // Load animation from src
    useEffect(() => {
      if (!src) return

      const load = async () => {
        try {
          setError(null)
          const data = await loadAnimation(src)
          setAnimation(data)
          setCurrentFrameIndex(0)
          onLoad?.(data)

          if (autoplay) {
            setIsPlaying(true)
            lastFrameTimeRef.current = performance.now()
            onPlay?.()
          }
        } catch (e) {
          const err = e instanceof Error ? e : new Error(String(e))
          setError(err)
          onError?.(err)
        }
      }

      load()
    }, [src, autoplay, onLoad, onError, onPlay])

    // Update from prop
    useEffect(() => {
      if (animationProp) {
        setAnimation(animationProp)
        setCurrentFrameIndex(0)
        onLoad?.(animationProp)

        if (autoplay) {
          setIsPlaying(true)
          lastFrameTimeRef.current = performance.now()
          onPlay?.()
        }
      }
    }, [animationProp, autoplay, onLoad, onPlay])

    // Handle resize
    useEffect(() => {
      if (!fit || !containerRef.current) return

      const observer = new ResizeObserver(() => {
        calculateFontSize()
      })
      observer.observe(containerRef.current)

      // Initial calculation
      calculateFontSize()

      return () => observer.disconnect()
    }, [fit, calculateFontSize])

    // Cleanup
    useEffect(() => {
      return () => {
        if (animationFrameRef.current) {
          cancelAnimationFrame(animationFrameRef.current)
        }
      }
    }, [])

    // Player state
    const state: PlayerState = useMemo(
      () => ({
        isPlaying,
        currentFrame: currentFrameIndex,
        totalFrames: animation?.frame_count || 0,
        fps: animation?.fps || 10,
        speed
      }),
      [isPlaying, currentFrameIndex, animation, speed]
    )

    // Imperative handle
    useImperativeHandle(ref, () => ({
      play,
      pause,
      stop,
      seek,
      seekProgress,
      state
    }))

    if (error) {
      return (
        <div ref={containerRef} className={className} style={{ ...containerStyle, color: '#ef4444' }}>
          Error: {error.message}
        </div>
      )
    }

    if (!animation) {
      return (
        <div ref={containerRef} className={className} style={{ ...containerStyle, color: '#6b7280' }}>
          Loading...
        </div>
      )
    }

    return (
      <div
        ref={containerRef}
        className={className}
        style={containerStyle}
        dangerouslySetInnerHTML={{ __html: frameHtml }}
      />
    )
  }
)

AsciiPlayer.displayName = 'AsciiPlayer'
