# ASCII Anime Creator

  [![Built with Claude Code](https://img.shields.io/badge/Built%20with-Claude%20Code-blueviolet)](https://claude.ai/code)                             


Convert video files to ASCII animations with a powerful Rust CLI and play them back with Vue or React web components.

## Features

- **Rust CLI** (`ascii-anime`) - FFmpeg-style interface for video-to-ASCII conversion
- **Multiple character sets** - Standard ASCII, blocks, braille, and custom ramps
- **Edge detection** - Sobel/Canny algorithms for sharper output
- **Color support** - ANSI 256 and truecolor (RGB)
- **Web players** - Vue 3 and React components for playback

## Installation

### CLI (Rust)

```bash
# Build from source
cargo build --release

# The binary will be at ./target/release/ascii-anime
```

### Web Components (npm)

```bash
# Vue
npm install @ascii-anime/vue

# React
npm install @ascii-anime/react
```

## CLI Usage

```bash
# Basic conversion
ascii-anime convert -i video.mp4 -o output.json

# With options
ascii-anime convert \
  -i movie.mp4 \
  -o animation.json \
  -w 120 \          # width in characters
  -r 15 \           # fps
  -c braille \      # charset
  --color truecolor \
  -e --edge-algo canny \
  --pretty

# Show video info
ascii-anime info -i video.mp4

# List character sets
ascii-anime charsets
```

### CLI Options

| Flag | Description | Default |
|------|-------------|---------|
| `-i, --input` | Input video file | (required) |
| `-o, --output` | Output file (.json or .yaml) | (required) |
| `-w, --width` | Output width in characters | 80 |
| `-H, --height` | Output height (auto if not set) | auto |
| `-r, --fps` | Frame rate | 10 |
| `-c, --charset` | standard, minimal, blocks, braille, extended | standard |
| `--color` | none, ansi256, truecolor | none |
| `-e, --edges` | Enable edge detection | false |
| `--edge-algo` | sobel or canny | canny |
| `--pretty` | Pretty-print output | false |

## Web Component Usage

### Vue 3

```vue
<script setup>
import { AsciiPlayer } from '@ascii-anime/vue'
</script>

<template>
  <AsciiPlayer
    src="/animation.json"
    :autoplay="true"
    :loop="true"
    :speed="1"
    font-size="10px"
    background-color="#000"
    @play="onPlay"
    @frame="onFrame"
  />
</template>
```

### React

```tsx
import { AsciiPlayer, AsciiPlayerRef } from '@ascii-anime/react'
import { useRef } from 'react'

function App() {
  const playerRef = useRef<AsciiPlayerRef>(null)

  return (
    <AsciiPlayer
      ref={playerRef}
      src="/animation.json"
      autoplay
      loop
      speed={1}
      fontSize="10px"
      backgroundColor="#000"
      onPlay={() => console.log('Playing')}
      onFrame={(i) => console.log('Frame:', i)}
    />
  )
}
```

### Props

| Prop | Type | Default | Description |
|------|------|---------|-------------|
| `src` | string | - | URL to animation JSON |
| `animation` | AsciiAnimation | - | Animation data object |
| `autoplay` | boolean | false | Auto-start playback |
| `loop` | boolean | true | Loop animation |
| `speed` | number | 1 | Playback speed multiplier |
| `fontFamily` | string | monospace | Font family |
| `fontSize` | string | 12px | Font size |
| `lineHeight` | number | 1.2 | Line height |
| `backgroundColor` | string | #1a1a1a | Background color |

### Methods (via ref)

- `play()` - Start playback
- `pause()` - Pause playback
- `stop()` - Stop and reset to frame 0
- `seek(frameIndex)` - Jump to specific frame
- `state` - Current player state

## Output Format

The CLI generates JSON/YAML with this structure:

```typescript
interface AsciiAnimation {
  version: string           // "1.0.0"
  metadata: {
    sourceFile: string
    outputWidth: number
    outputHeight: number
    outputFps: number
    frameCount: number
    durationMs: number
  }
  renderConfig: {
    charset: string
    colorMode: 'none' | 'ansi256' | 'truecolor'
    inverted: boolean
  }
  frames: Array<{
    index: number
    timestampMs: number
    rows: Array<{
      text?: string              // Monochrome
      cells?: Array<{            // Colored
        char: string
        fg?: number | string     // ANSI index or "#RRGGBB"
      }>
    }>
  }>
}
```

## Character Sets

| Set | Description | Resolution |
|-----|-------------|------------|
| standard | 70-level ASCII ramp | 1x |
| minimal | 10-level simple ramp | 1x |
| blocks | Unicode block chars | 1x |
| braille | Unicode braille (U+2800-28FF) | 4x |
| extended | 60-level optimized | 1x |

## Requirements

- **FFmpeg** - Must be installed and in PATH for video decoding
- **Rust 1.70+** - For building the CLI
- **Node.js 18+** - For web component development

## Project Structure

```
ascii-anime-creator/
├── Cargo.toml           # Rust CLI
├── src/                 # Rust source
│   ├── cli/             # CLI argument parsing
│   ├── video/           # FFmpeg integration
│   ├── ascii/           # ASCII conversion
│   ├── processing/      # Edge detection, pipeline
│   └── output/          # JSON/YAML serialization
├── packages/
│   ├── core/            # @ascii-anime/core - shared types
│   ├── vue/             # @ascii-anime/vue - Vue component
│   └── react/           # @ascii-anime/react - React component
└── pnpm-workspace.yaml
```

## License

MIT
