<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { ref, onUnmounted } from 'vue';
import CodeBlock from '@/components/CodeBlock.vue';
import FeatureCard from '@/components/FeatureCard.vue';
import FeatureHeader from '@/components/FeatureHeader.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/AppLayout.vue';
import { type BreadcrumbItem } from '@/types';
import { show as httpException } from '@/wayfinder/features/errors/http_exceptions';

const breadcrumbs: BreadcrumbItem[] = [
    { title: 'Error Handling' },
    { title: 'HTTP Exceptions' },
];

const eventLog = ref<string[]>([]);
const interceptEnabled = ref(false);
let removeListener: (() => void) | null = null;

function log(message: string) {
    eventLog.value.unshift(`${new Date().toLocaleTimeString()} - ${message}`);
    if (eventLog.value.length > 15) eventLog.value.pop();
}

function toggleIntercept() {
    if (interceptEnabled.value) {
        removeListener?.();
        removeListener = null;
        interceptEnabled.value = false;
        log('Global httpException listener removed');
    } else {
        removeListener = router.on('httpException', (event) => {
            event.preventDefault();
            log(
                `Intercepted HTTP ${event.detail.response.status}. Default error modal suppressed.`,
            );
        });
        interceptEnabled.value = true;
        log('Global httpException listener registered');
    }
}

function triggerUnhandledError() {
    router.get(
        httpException.url('unhandled'),
        {},
        {
            preserveScroll: true,
            preserveState: true,
            onHttpException: (response) => {
                log(`onHttpException callback fired: HTTP ${response.status}`);
                if (interceptEnabled.value) {
                    return false;
                }
            },
        },
    );
}

onUnmounted(() => {
    removeListener?.();
});
</script>

<template>
    <Head title="HTTP Exceptions" />

    <AppLayout :breadcrumbs="breadcrumbs">
        <div class="flex h-full flex-1 flex-col gap-6 p-4">
            <FeatureHeader
                title="HTTP Exceptions"
                docs="advanced/error-handling"
                handler="src/http/handlers/features/errors/http_exceptions.rs"
            >
                Errors handled by the
                <code class="text-xs">error_page()</code> hook on
                <code class="text-xs">HandleInertiaRequests</code> render as
                full Inertia pages. Unhandled errors can be intercepted
                client-side with <code class="text-xs">onHttpException</code>.
            </FeatureHeader>

            <div class="grid gap-6 lg:grid-cols-2">
                <FeatureCard
                    title="Server-Handled Errors"
                    description="These status codes are handled by the error_page() hook on HandleInertiaRequests and render the ErrorPage component. Use your browser's back button to return."
                >
                    <div class="flex flex-wrap gap-2">
                        <Button as-child variant="outline" size="sm">
                            <Link :href="httpException.url('403')">
                                403 Forbidden
                            </Link>
                        </Button>
                        <Button as-child variant="outline" size="sm">
                            <Link :href="httpException.url('404')">
                                404 Not Found
                            </Link>
                        </Button>
                        <Button as-child variant="destructive" size="sm">
                            <Link :href="httpException.url('500')">
                                500 Server Error
                            </Link>
                        </Button>
                    </div>
                </FeatureCard>

                <FeatureCard
                    title="Client-Side Interception"
                    description="Errors NOT handled server-side trigger the httpException event. Enable interception to suppress the default error modal and stay on this page."
                >
                    <div class="space-y-4">
                        <div class="flex items-center gap-3">
                            <Button
                                :variant="
                                    interceptEnabled ? 'default' : 'outline'
                                "
                                size="sm"
                                @click="toggleIntercept"
                            >
                                {{ interceptEnabled ? 'Disable' : 'Enable' }}
                                Interception
                            </Button>
                            <Badge
                                :variant="
                                    interceptEnabled ? 'default' : 'secondary'
                                "
                            >
                                {{ interceptEnabled ? 'Active' : 'Inactive' }}
                            </Badge>
                        </div>
                        <Button
                            variant="outline"
                            size="sm"
                            @click="triggerUnhandledError"
                        >
                            418 I'm a Teapot
                        </Button>
                        <p class="text-xs text-muted-foreground">
                            Without interception, this shows the default error
                            modal. With interception enabled,
                            <code>event.preventDefault()</code> suppresses it.
                        </p>
                    </div>
                </FeatureCard>

                <FeatureCard info-card class="lg:col-span-2" title="Event Log">
                    <template #header-action>
                        <Button variant="ghost" size="sm" @click="eventLog = []"
                            >Clear</Button
                        >
                    </template>
                    <div
                        v-if="eventLog.length"
                        class="max-h-48 space-y-1 overflow-y-auto"
                    >
                        <div
                            v-for="(entry, i) in eventLog"
                            :key="i"
                            class="rounded bg-muted px-2 py-1 font-mono text-xs"
                        >
                            {{ entry }}
                        </div>
                    </div>
                    <p v-else class="text-xs text-muted-foreground">
                        Enable interception and trigger an error to see events.
                    </p>
                </FeatureCard>

                <FeatureCard
                    info-card
                    class="lg:col-span-2"
                    title="API Reference"
                >
                    <div class="grid gap-3 sm:grid-cols-2">
                        <CodeBlock
                            title="Server-side (handled):"
                            code='// src/http/middleware/handle_inertia_requests.rs
impl inertia::Middleware for HandleInertiaRequests {
    fn error_page(&amp;self) -> Option&lt;&amp;str&gt; {
        Some("ErrorPage")
    }
}'
                        />
                        <CodeBlock
                            title="Client-side (intercepted):"
                            code="router.on('httpException', (event) => {
  console.log(event.detail.response)
  event.preventDefault()
})"
                        />
                    </div>
                </FeatureCard>
            </div>
        </div>
    </AppLayout>
</template>
