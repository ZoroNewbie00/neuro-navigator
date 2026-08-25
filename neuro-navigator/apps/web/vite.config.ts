import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
	plugins: [sveltekit()],
	server: {
		proxy: {
			'/api': {
				target: process.env.VITE_API_URL ?? 'http://localhost:8080',
				changeOrigin: true,
			},
			'/ws': {
				target: process.env.VITE_WS_URL ?? 'ws://localhost:8080',
				ws: true,
				changeOrigin: true,
			},
		},
	},
	optimizeDeps: {
		exclude: ['mapbox-gl'],
	},
});
