/**
 * ASCII Animation Core Types
 * Matches the new simplified output format (GhosttyFetch style)
 */

export interface AsciiAnimation {
  source: string
  frame_count: number
  lines_per_frame: number
  max_width: number
  fps: number
  color_mode: string // "none", "ansi", "truecolor"
  frames: string[] // Each frame is newline-joined string with <span class="X"> color markers
}

/**
 * Player options
 */
export interface PlayerOptions {
  autoplay?: boolean
  loop?: boolean
  speed?: number
  fontFamily?: string
  fontSize?: string
  lineHeight?: number
  backgroundColor?: string
}

/**
 * Player state
 */
export interface PlayerState {
  isPlaying: boolean
  currentFrame: number
  totalFrames: number
  fps: number
  speed: number
}

/**
 * Color class mappings (matches Rust output)
 */
export const COLOR_CLASSES: Record<string, string> = {
  b: '#9333ea', // brand/accent (purple)
  r: '#ef4444', // red
  g: '#22c55e', // green
  bl: '#3b82f6', // blue
  y: '#eab308', // yellow
  c: '#06b6d4', // cyan
  m: '#d946ef', // magenta
  w: '#f5f5f5', // white
  d: '#6b7280', // dim/gray
}

/**
 * Parse a frame string into lines
 */
export function parseFrame(frame: string): string[] {
  return frame.split('\n')
}

/**
 * Render frame HTML with color span support
 * Input: frame string with <span class="X">text</span> markers
 * Output: HTML string with inline styles
 */
export function renderFrameToHtml(frame: string): string {
  // First, escape the entire frame, then restore and convert color spans
  let result = ''
  let lastIndex = 0
  // Use lazy match (.*?) to handle content containing < or > characters
  const spanRegex = /<span class="([^"]+)">([\s\S]*?)<\/span>/g
  let match

  while ((match = spanRegex.exec(frame)) !== null) {
    // Escape content before this span
    if (match.index > lastIndex) {
      result += escapeHtml(frame.slice(lastIndex, match.index))
    }

    // Convert the span with inline style
    const className = match[1]
    const content = match[2]
    const color = COLOR_CLASSES[className] || '#ffffff'
    result += `<span style="color:${color}">${escapeHtml(content)}</span>`

    lastIndex = match.index + match[0].length
  }

  // Escape remaining content after last span
  if (lastIndex < frame.length) {
    result += escapeHtml(frame.slice(lastIndex))
  }

  return result
}

/**
 * Escape HTML special characters (for non-span content)
 */
export function escapeHtml(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#039;')
}

/**
 * Load animation from URL
 */
export async function loadAnimation(url: string): Promise<AsciiAnimation> {
  const response = await fetch(url)
  if (!response.ok) {
    throw new Error(`Failed to load animation: ${response.statusText}`)
  }

  const text = await response.text()

  try {
    return JSON.parse(text)
  } catch {
    throw new Error('Invalid animation format. Expected JSON.')
  }
}

/**
 * Calculate font size to fit animation in container
 */
export function calculateFitFontSize(
  containerWidth: number,
  containerHeight: number,
  charWidth: number,
  charHeight: number,
  lineHeight: number = 1.0
): number {
  // Estimate character aspect ratio (width:height is typically ~0.6 for monospace)
  const charAspect = 0.6

  // Calculate font size based on width
  const fontSizeByWidth = (containerWidth / charWidth) / charAspect

  // Calculate font size based on height
  const fontSizeByHeight = containerHeight / (charHeight * lineHeight)

  // Use the smaller of the two to fit in container
  return Math.floor(Math.min(fontSizeByWidth, fontSizeByHeight))
}
