export async function appsFetch(url: string, init: RequestInit = {}) {
    const headers = new Headers(init.headers);
    const token = document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]')?.content;

    if (token) headers.set('X-CSRF-TOKEN', token);
    if (init.body && !headers.has('Content-Type')) headers.set('Content-Type', 'application/json');
    headers.set('Accept', 'application/json');

    return fetch(url, { ...init, headers, credentials: 'include' });
}
