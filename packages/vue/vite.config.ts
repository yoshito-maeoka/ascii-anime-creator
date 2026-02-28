import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import { resolve } from 'path'

export default defineConfig({
  plugins: [vue()],
  build: {
    lib: {
      entry: resolve(__dirname, 'src/index.ts'),
      name: 'AsciiAnimeVue',
      fileName: 'index'
    },
    rollupOptions: {
      external: ['vue', '@ascii-anime/core'],
      output: {
        globals: {
          vue: 'Vue',
          '@ascii-anime/core': 'AsciiAnimeCore'
        }
      }
    }
  }
})
