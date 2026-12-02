/**
 * The JSON shapes of the Rust models in `src/models`, as `#[model]` serializes them: every column,
 * plus relationships and counts only when the handler loads them.
 */

export type Organization = {
    id: number;
    name: string;
    created_at: string;
    updated_at: string;
    contacts_count?: number;
};

export type Contact = {
    id: number;
    first_name: string;
    last_name: string;
    email: string | null;
    phone: string | null;
    organization_id: number | null;
    is_favorite: boolean;
    created_at: string;
    updated_at: string;
    organization?: Organization | null;
};

export type Note = {
    id: number;
    body: string;
    contact_id: number;
    user_id: number;
    created_at: string;
    updated_at: string;
    contact?: Contact;
    user?: {
        id: number;
        name: string;
        email: string;
    };
};

/** A page of `paginate` results, from Laravel Rust's `Paginator`. */
export type Paginator<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
    links: {
        url: string | null;
        label: string;
        page?: number;
        active: boolean;
    }[];
};

/** A page of `cursor_paginate` results, from Laravel Rust's `CursorPaginator`. */
export type CursorPaginator<T> = {
    data: T[];
    path: string;
    per_page: number;
    next_cursor: string | null;
    next_page_url: string | null;
    prev_cursor: string | null;
    prev_page_url: string | null;
};
