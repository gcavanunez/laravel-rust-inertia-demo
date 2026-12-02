import type { User } from './auth';

// The props `HandleInertiaRequests::share` sends with every page, in src/http/middleware/handle_inertia_requests.rs...
declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            auth: { user: User | null };
            sidebarOpen: boolean;
            queryMethod: boolean;
            status: string | null;
            demoResetAt: string | null;
        };
    }
}
