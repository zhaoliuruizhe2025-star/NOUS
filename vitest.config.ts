import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';

// Frozen historical test copies and downloaded runtime sources are evidence,
// not active product tests. Keep `npm test` reproducible as the repository grows.
export default defineConfig({plugins:[react()],test:{include:['tests/**/*.test.{ts,tsx}'],maxWorkers:4}});
