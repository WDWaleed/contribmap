import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'

/**
 * Where `contribmap serve` is listening during development.
 *
 * The dev server proxies `/api` to it, so the page's requests are same-origin
 * and the token still arrives in the URL fragment — the production path,
 * unchanged.
 */
const target = process.env['CONTRIBMAP_URL'] ?? 'http://127.0.0.1:43117'

export default defineConfig({
    plugins: [react(), tailwindcss()],
    server: {
        port: 5173,
        proxy: {
            '/api': {
                target,
                changeOrigin: false,
                // The server refuses a write whose `Origin` is not its own (D18), which
                // is right in production and would block the dev page. The proxy speaks
                // to the server as the server, so the header is rewritten here rather
                // than the check being weakened there.
                configure: (proxy) => {
                    // `ProxyServer` extends an event emitter but the declared type drops
                    // `on`, so the listener is attached through a narrow cast rather than
                    // by weakening the check on the server.
                    const emitter = proxy as unknown as {
                        on(
                            event: 'proxyReq',
                            handler: (request: {
                                setHeader(n: string, v: string): void
                            }) => void,
                        ): void
                    }
                    emitter.on('proxyReq', (request) => {
                        request.setHeader('Origin', target)
                    })
                },
            },
        },
    },
    build: {
        outDir: 'dist',
        emptyOutDir: true,
        sourcemap: true,
    },
})
