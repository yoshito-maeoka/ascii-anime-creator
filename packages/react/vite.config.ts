import { defineConfig } from 'vite'
import { resolve } from 'path'

export default defineConfig({
  build: {
    lib: {
      entry: resolve(__dirname, 'src/index.ts'),
      name: 'AsciiAnimeReact',
      fileName: 'index'
    },
    rollupOptions: {
      external: ['react', 'react/jsx-runtime', '@ascii-anime/core'],
      output: {
        globals: {
          react: 'React',
          'react/jsx-runtime': 'ReactJsxRuntime',
          '@ascii-anime/core': 'AsciiAnimeCore'
        }
      }
    }
  }
})
