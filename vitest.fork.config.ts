import { defineConfig } from 'vitest/config'
import react from '@vitejs/plugin-react'
import { forkOverlay } from './vite.fork-overlay'

// Upstream tests run against upstream code (vitest.config.ts); these run against the fork.
export default defineConfig({
  plugins: [forkOverlay(), react()],
  test: {
    environment: 'jsdom',
    include: ['src/fork/**/*.spec.{ts,tsx}'],
    setupFiles: ['src/test-setup.ts'],
  },
})
