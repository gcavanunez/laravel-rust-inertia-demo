import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins, type Plugin } from 'vite-plus';
import { generate as generateRoutes } from './scripts/wayfinder.mjs';

// Regenerates the typed route helpers when the Rust routes or handlers change...
function wayfinder(): Plugin {
    let pending: ReturnType<typeof setTimeout> | undefined;

    const regenerate = () =>
        generateRoutes().catch((error: { stderr?: string; message: string }) =>
            console.error(`[wayfinder] ${error.stderr || error.message}`),
        );

    return {
        name: 'laravel-rust-wayfinder',
        async buildStart() {
            if (!process.env.WAYFINDER_SKIP) {
                await regenerate();
            }
        },
        configureServer(server) {
            server.watcher.add(['src/routes', 'src/http/handlers']);
            server.watcher.on('change', (file) => {
                if (
                    /src[\\/](routes|http[\\/]handlers)[\\/].*\.rs$/.test(file)
                ) {
                    clearTimeout(pending);
                    pending = setTimeout(regenerate, 500);
                }
            });
        },
    };
}

export default defineConfig(({ command }) => ({
    // Expose the project root to the client so SourceLinks can open files in your editor during development
    define:
        command === 'serve'
            ? { __PROJECT_ROOT__: JSON.stringify(process.cwd()) }
            : {},
    plugins: lazyPlugins(() => [
        wayfinder(),
        laravel({
            input: ['resources/js/app.ts'],
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        tailwindcss(),
        vue({
            template: {
                transformAssetUrls: {
                    base: null,
                    includeAbsolute: false,
                },
            },
        }),
    ]),
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**', '**/.agents/**'] },
    },
    lint: {
        plugins: ['vue', 'typescript', 'import'],
        env: {
            browser: true,
            node: true,
        },
        ignorePatterns: [
            'node_modules/**',
            'public/**',
            'bootstrap/ssr/**',
            'storage/**',
            'target/**',
            'resources/js/components/ui/*',
            'resources/js/wayfinder/**',
        ],
        rules: {
            'typescript/no-explicit-any': 'off',
            'typescript/consistent-type-imports': [
                'error',
                {
                    prefer: 'type-imports',
                    fixStyle: 'separate-type-imports',
                },
            ],
        },
        options: {
            denyWarnings: true,
            typeAware: true,
        },
    },
    fmt: {
        printWidth: 80,
        tabWidth: 4,
        singleQuote: true,
        semi: true,
        singleAttributePerLine: false,
        htmlWhitespaceSensitivity: 'css',
        sortPackageJson: false,
        ignorePatterns: [
            '**/*.md',
            '.agents/**',
            '.github/**',
            'resources/js/components/ui/*',
            'resources/js/wayfinder/**',
            'resources/views/**',
        ],
        overrides: [
            {
                files: ['**/*.yml'],
                options: { tabWidth: 2 },
            },
        ],
        sortTailwindcss: {
            functions: ['clsx', 'cn', 'cva'],
            stylesheet: 'resources/css/app.css',
        },
    },
}));
