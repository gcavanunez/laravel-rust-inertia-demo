/**
 * Typed route helpers for the generated modules in `resources/js/wayfinder`.
 *
 * `npm run wayfinder` reads `laravel route:list --json` and writes one module per Rust handler
 * module, mirroring Laravel Wayfinder: `contacts.show(1)` returns `{ url: '/contacts/1', method:
 * 'get' }`, `contacts.show.url(1)` returns the URL, and `contacts.update.form(1)` returns the
 * attributes for a `<Form>`. Route parameters are read from each URL's `{parameter}` segments, so
 * a missing parameter is a type error.
 */

export type Method =
    | 'get'
    | 'head'
    | 'post'
    | 'put'
    | 'patch'
    | 'delete'
    | 'options';

export type RouteDefinition<M extends Method = Method> = {
    url: string;
    method: M;
};

export type RouteFormDefinition<M extends 'get' | 'post' = 'get' | 'post'> = {
    action: string;
    method: M;
};

type QueryValue = string | number | boolean | null | undefined;

export type RouteQueryOptions = {
    query?: Record<string, QueryValue | QueryValue[]>;
    mergeQuery?: Record<string, QueryValue | QueryValue[]>;
};

export type ParameterValue = string | number | { id: string | number };

type ParametersOf<Url extends string> =
    Url extends `${string}{${infer Parameter}}${infer Rest}`
        ? Parameter | ParametersOf<Rest>
        : never;

type RequiredParameters<Url extends string> = Exclude<
    ParametersOf<Url>,
    `${string}?`
>;

type OptionalParameters<Url extends string> =
    ParametersOf<Url> extends infer Parameter
        ? Parameter extends `${infer Name}?`
            ? Name
            : never
        : never;

type ParameterObject<Url extends string> = {
    [Name in RequiredParameters<Url>]: ParameterValue;
} & {
    [Name in OptionalParameters<Url>]?: ParameterValue;
};

type ParameterArguments<Url extends string> =
    | ParameterObject<Url>
    | ParameterValue
    | ParameterValue[];

export type RouteArguments<Url extends string> = [ParametersOf<Url>] extends [
    never,
]
    ? [options?: RouteQueryOptions]
    : [RequiredParameters<Url>] extends [never]
      ? [args?: ParameterArguments<Url>, options?: RouteQueryOptions]
      : [args: ParameterArguments<Url>, options?: RouteQueryOptions];

type FormMethod<M extends Method> = M extends 'get' | 'head' ? 'get' : 'post';

export type Route<Url extends string, Methods extends readonly Method[]> = {
    (...args: RouteArguments<Url>): RouteDefinition<Methods[0]>;
    url(...args: RouteArguments<Url>): string;
    form(
        ...args: RouteArguments<Url>
    ): RouteFormDefinition<FormMethod<Methods[0]>>;
    definition: { methods: Methods; url: Url };
} & {
    [M in Methods[number]]: (
        ...args: RouteArguments<Url>
    ) => RouteDefinition<M>;
};

export function defineRoute<
    const Url extends string,
    const Methods extends readonly Method[],
>(definition: { url: Url; methods: Methods }): Route<Url, Methods> {
    const toUrl = (...args: unknown[]) => buildUrl(definition.url, args);

    const route = (...args: unknown[]) => ({
        url: toUrl(...args),
        method: definition.methods[0],
    });

    route.url = toUrl;
    route.definition = definition;
    route.form = (...args: unknown[]) =>
        formFor(definition.methods[0], toUrl(...args));

    for (const method of definition.methods) {
        Object.assign(route, {
            [method]: (...args: unknown[]) => ({ url: toUrl(...args), method }),
        });
    }

    return route as unknown as Route<Url, Methods>;
}

function formFor(method: Method, url: string): RouteFormDefinition {
    if (method === 'get' || method === 'head') {
        return { action: url, method: 'get' };
    }

    if (method === 'post') {
        return { action: url, method: 'post' };
    }

    // HTML forms only send GET and POST, so other methods are spoofed with `_method`...
    return {
        action: withQuery(url, { _method: method.toUpperCase() }),
        method: 'post',
    };
}

function buildUrl(template: string, args: unknown[]): string {
    const parameters = [...template.matchAll(/\{(\w+)(\?)?\}/g)].map(
        ([, name, optional]) => ({
            name,
            optional: optional === '?',
        }),
    );

    const [values, options] = parameters.length
        ? [
              parameterValues(parameters, args[0]),
              args[1] as RouteQueryOptions | undefined,
          ]
        : [{}, args[0] as RouteQueryOptions | undefined];

    let url = template;

    for (const { name, optional } of parameters) {
        const value = values[name];

        if (value === undefined || value === '') {
            if (!optional) {
                throw new Error(
                    `Missing the "${name}" parameter for ${template}.`,
                );
            }

            url = url.replace(new RegExp(`/?\\{${name}\\?\\}`), '');
            continue;
        }

        url = url.replace(
            new RegExp(`\\{${name}\\??\\}`),
            encodeURIComponent(value),
        );
    }

    return withQuery(url || '/', queryFor(options));
}

function parameterValues(
    parameters: { name: string }[],
    args: unknown,
): Record<string, string | undefined> {
    const values: Record<string, string | undefined> = {};

    if (Array.isArray(args)) {
        parameters.forEach(
            ({ name }, index) => (values[name] = routeKey(args[index])),
        );
    } else if (isRecord(args) && parameters.some(({ name }) => name in args)) {
        parameters.forEach(({ name }) => (values[name] = routeKey(args[name])));
    } else if (args !== undefined) {
        values[parameters[0].name] = routeKey(args);
    }

    return values;
}

function routeKey(value: unknown): string | undefined {
    const key = isRecord(value) && 'id' in value ? value.id : value;

    return typeof key === 'string' || typeof key === 'number'
        ? String(key)
        : undefined;
}

function queryFor(
    options?: RouteQueryOptions,
): Record<string, QueryValue | QueryValue[]> {
    if (options?.mergeQuery && typeof window !== 'undefined') {
        const current = Object.fromEntries(
            new URLSearchParams(window.location.search),
        );

        return { ...current, ...options.mergeQuery };
    }

    return options?.query ?? {};
}

function withQuery(
    url: string,
    query: Record<string, QueryValue | QueryValue[]>,
): string {
    const search = new URLSearchParams();

    for (const [key, value] of Object.entries(query)) {
        for (const item of Array.isArray(value) ? value : [value]) {
            if (item === undefined || item === null) {
                continue;
            }

            search.append(
                Array.isArray(value) ? `${key}[]` : key,
                typeof item === 'boolean' ? (item ? '1' : '0') : String(item),
            );
        }
    }

    const string = search.toString();

    return string ? `${url}${url.includes('?') ? '&' : '?'}${string}` : url;
}

function isRecord(value: unknown): value is Record<string, unknown> {
    return typeof value === 'object' && value !== null;
}
