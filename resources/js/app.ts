import { createInertiaApp, router } from '@inertiajs/vue3';
import { echo } from '@inertiajs/vue3/echo';
import '../css/app.css';
import { initializeTheme } from './composables/useAppearance';
import { configureEcho } from '@laravel/echo-vue';

// Laravel Rust broadcasts events under their struct names, without an `App.Events` namespace...
configureEcho({
    broadcaster: 'reverb',
    namespace: false,
});

const appName = import.meta.env.VITE_APP_NAME || 'Inertia Kitchen Sink';

void createInertiaApp({
    live: echo(),
    title: (title) => (title ? `${title} - ${appName}` : appName),
    defaults: {
        visitOptions: (href, options) => ({
            preserveScroll: options?.preserveScroll ?? 'errors',
            ...options,
        }),
    },
});

// This will set light / dark mode on page load...
initializeTheme();

// `laravel dev` rebuilds the server when Rust changes, so pick up the new backend once it's back...
if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
