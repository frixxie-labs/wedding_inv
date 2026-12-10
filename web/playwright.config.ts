import { defineConfig, devices } from '@playwright/test';

// The web app proxies /api to the Rust API, so e2e tests run both against
// one origin. The API needs DATABASE_URL (see .env.example).
export default defineConfig({
	testMatch: '**/*.e2e.{ts,js}',
	use: { baseURL: 'http://127.0.0.1:4173' },
	projects: [
		{ name: 'mobile', use: { ...devices['Pixel 7'] } },
		{ name: 'desktop', use: { ...devices['Desktop Chrome'] } }
	],
	webServer: [
		{
			command: 'cargo run --manifest-path ../api/Cargo.toml --bin api -- --migrate',
			url: 'http://127.0.0.1:3000/api/health',
			env: { RATE_LIMIT_BURST: '1000' },
			reuseExistingServer: !process.env.CI,
			timeout: 300_000
		},
		{
			// Bind explicitly: `localhost` can resolve to ::1 only (e.g. in Kubernetes runner pods).
			command: 'pnpm run build && pnpm run preview --host 127.0.0.1',
			url: 'http://127.0.0.1:4173/',
			reuseExistingServer: !process.env.CI
		}
	]
});
