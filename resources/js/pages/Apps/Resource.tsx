import { useCallback, useEffect, useRef, useState } from 'react';
import AppLayout from '../../layouts/AppLayout';
import { appsFetch } from '../../lib/api';

type Field = { key: string; label: string; type?: string; required?: boolean; api?: string; valueField?: string; labelField?: string; options?: string[]; secret?: boolean };
type Column = { key: string; label: string; show?: string; secret?: boolean };
type Config = { title: string; api: string; columns: Column[]; fields: Field[]; searchPlaceholder?: string; deleteLabel?: string };
type Row = Record<string, unknown> & { id: string; created_at?: string };

export default function ResourcePage({ config }: { config: Config }) {
    const [rows, setRows] = useState<Row[]>([]);
    const [lookups, setLookups] = useState<Record<string, Row[]>>({});
    const [search, setSearch] = useState('');
    const [cursor, setCursor] = useState<string | null>(null);
    const [hasMore, setHasMore] = useState(true);
    const [loading, setLoading] = useState(false);
    const [error, setError] = useState('');
    const [editing, setEditing] = useState<Row | null>(null);
    const [viewing, setViewing] = useState<Row | null>(null);
    const [saving, setSaving] = useState(false);
    const scroll = useRef<HTMLDivElement>(null);
    const abort = useRef<AbortController | null>(null);
    const loadingRef = useRef(false);
    const timer = useRef<number | undefined>(undefined);
    const limit = 50;

    const loadRows = useCallback(async (term: string, before: string | null, replace = false) => {
        if (loadingRef.current && !replace) return;
        abort.current?.abort();
        const controller = new AbortController();
        abort.current = controller;
        loadingRef.current = true;
        setLoading(true);
        setError('');
        try {
            const params = new URLSearchParams({ search: term, limit: String(limit) });
            if (before) params.set('before', before);
            const response = await appsFetch(`${config.api}?${params}`, { signal: controller.signal });
            if (!response.ok) throw new Error((await response.json().catch(() => null))?.message ?? 'Could not load records');
            const result = await response.json() as Row[];
            setRows((current) => replace ? result : [...current, ...result]);
            setCursor(result.at(-1)?.created_at ?? null);
            setHasMore(result.length === limit);
        } catch (caught) {
            if (!(caught instanceof DOMException && caught.name === 'AbortError')) setError(caught instanceof Error ? caught.message : 'Could not load records');
        } finally {
            loadingRef.current = false;
            setLoading(false);
        }
    }, [config.api]);

    useEffect(() => {
        void loadRows('', null, true);
        const dropdowns = config.fields.filter((field) => field.api);
        Promise.all(dropdowns.map(async (field) => {
            const response = await fetch(field.api!, { credentials: 'include' });
            if (response.ok) return [field.key, await response.json() as Row[]] as const;
            return [field.key, []] as const;
        })).then((entries) => setLookups(Object.fromEntries(entries))).catch(() => undefined);
        return () => abort.current?.abort();
    }, [config.api]);

    function changeSearch(value: string) {
        setSearch(value);
        setCursor(null);
        setHasMore(true);
        setRows([]);
        window.clearTimeout(timer.current);
        timer.current = window.setTimeout(() => void loadRows(value, null, true), 250);
    }

    async function save(event: React.FormEvent<HTMLFormElement>) {
        event.preventDefault();
        if (!editing) return;
        setSaving(true);
        setError('');
        const form = new FormData(event.currentTarget);
        const data: Record<string, unknown> = {};
        for (const field of config.fields) {
            const value = form.get(field.key);
            data[field.key] = field.type === 'checkbox' ? form.has(field.key) : value === '' ? null : value;
        }
        try {
            const response = await appsFetch(editing.id ? `${config.api}/${editing.id}` : config.api, {
                method: editing.id ? 'PUT' : 'POST', credentials: 'include',
                headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
                body: JSON.stringify(data),
            });
            if (!response.ok) throw new Error((await response.json().catch(() => null))?.message ?? 'Could not save record');
            setEditing(null);
            setCursor(null);
            setHasMore(true);
            await loadRows(search, null, true);
        } catch (caught) {
            setError(caught instanceof Error ? caught.message : 'Could not save record');
        } finally { setSaving(false); }
    }

    async function remove(row: Row) {
        if (!window.confirm(`Delete ${String(row[config.deleteLabel ?? config.columns[0]?.key] ?? 'this record')}?`)) return;
        const response = await appsFetch(`${config.api}/${row.id}`, { method: 'DELETE' });
        if (!response.ok) { setError('Could not delete record'); return; }
        setCursor(null);
        await loadRows(search, null, true);
    }

    function handleScroll() {
        const el = scroll.current;
        if (el && hasMore && !loading && el.scrollTop + el.clientHeight >= el.scrollHeight - 300) void loadRows(search, cursor);
    }

    return <AppLayout title={config.title}>
        <div className="flex h-full min-h-[32rem] flex-col overflow-hidden">
            <div className="mb-4 flex shrink-0 items-center justify-between gap-4">
                <div className="min-w-0"><h2 className="truncate text-xl font-semibold tracking-tight text-white">{config.title}</h2><p className="mt-0.5 text-xs text-zinc-600">Manage {config.title.toLowerCase()} records</p></div>
                <button onClick={() => setEditing({ id: '' } as Row)} className="shrink-0 rounded-lg bg-teal-500 px-4 py-2 text-sm font-semibold text-zinc-950 transition hover:bg-teal-400">+ Add</button>
            </div>
            <div className="relative mb-4 shrink-0"><span className="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-zinc-600">⌕</span><input value={search} onChange={(event) => changeSearch(event.target.value)} placeholder={config.searchPlaceholder ?? 'Search...'} className="w-full rounded-lg border border-zinc-700 bg-zinc-900/70 py-2.5 pl-10 pr-4 text-sm text-zinc-100 outline-none placeholder:text-zinc-600 focus:border-teal-500/60 focus:ring-2 focus:ring-teal-500/10" /></div>
            {error && <p className="mb-3 rounded-lg border border-red-500/20 bg-red-500/10 px-3 py-2 text-sm text-red-300">{error}</p>}
            <div ref={scroll} onScroll={handleScroll} className="app-table-scroll min-h-0 flex-1 overflow-auto rounded-xl border border-zinc-800 bg-zinc-900/60 shadow-lg shadow-black/10">
                <table className="w-full min-w-max text-sm"><thead className="sticky top-0 z-30 border-b border-zinc-800 bg-zinc-900"><tr>{config.columns.map((column) => <th key={column.key} className="whitespace-nowrap p-3 text-left text-xs font-semibold uppercase tracking-wider text-zinc-500">{column.label}</th>)}<th className="sticky right-0 top-0 z-40 border-l border-zinc-800 bg-zinc-900 p-3 text-left text-xs font-semibold uppercase tracking-wider text-zinc-500">Actions</th></tr></thead>
                    <tbody>{rows.map((row) => <tr key={row.id} className="group border-b border-zinc-800/70 last:border-0 hover:bg-zinc-800/40">{config.columns.map((column) => <td key={column.key} className="max-w-80 truncate p-3 text-zinc-300">{formatValue(row, column, lookups)}</td>)}<td className="sticky right-0 z-20 border-l border-zinc-800 bg-zinc-900 p-3 group-hover:bg-zinc-800"><div className="flex items-center gap-1.5"><Action title="View" onClick={() => setViewing(row)}>◉</Action><Action title="Edit" onClick={() => setEditing(row)}>✎</Action><Action title="Delete" onClick={() => void remove(row)}>×</Action></div></td></tr>)}</tbody>
                </table>
                {loading && <div className="flex items-center justify-center gap-3 border-t border-zinc-800 p-6 text-sm text-zinc-600"><span className="size-4 animate-spin rounded-full border-2 border-zinc-700 border-t-teal-400" />Loading...</div>}
                {!loading && !rows.length && <div className="border-t border-zinc-800 p-12 text-center"><p className="text-sm font-medium text-zinc-400">No data found</p><p className="mt-1 text-xs text-zinc-600">There are no records to display.</p></div>}
                {!hasMore && rows.length > 0 && <p className="border-t border-zinc-800 p-3 text-center text-xs text-zinc-600">End of results · {rows.length} loaded</p>}
            </div>
        </div>
        {(editing || viewing) && <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4" onMouseDown={(event) => { if (event.target === event.currentTarget) { setEditing(null); setViewing(null); } }}>
            <section className="max-h-[90vh] w-full max-w-xl overflow-y-auto rounded-2xl border border-zinc-700 bg-zinc-900 shadow-2xl">
                <div className="flex items-center justify-between border-b border-zinc-800 px-5 py-4"><h3 className="font-semibold text-white">{viewing ? `View ${config.title}` : editing?.id ? `Edit ${config.title}` : `New ${config.title}`}</h3><button onClick={() => { setEditing(null); setViewing(null); }} className="text-zinc-500 hover:text-white">×</button></div>
                {viewing ? <dl className="grid gap-4 p-5 sm:grid-cols-2">{config.fields.map((field) => <div key={field.key}><dt className="text-xs uppercase tracking-wider text-zinc-600">{field.label}</dt><dd className="mt-1 break-words text-sm text-zinc-200">{field.secret && viewing[field.key] ? '••••••••' : String(viewing[field.key] ?? '—')}</dd></div>)}</dl> : <form onSubmit={save} className="space-y-4 p-5">{config.fields.map((field) => <FieldInput key={field.key} field={field} value={editing?.[field.key]} lookup={lookups[field.key]} />)}<div className="flex justify-end gap-2 pt-2"><button type="button" onClick={() => setEditing(null)} className="rounded-lg border border-zinc-700 px-4 py-2 text-sm text-zinc-400 hover:bg-zinc-800">Cancel</button><button disabled={saving} className="rounded-lg bg-teal-500 px-4 py-2 text-sm font-semibold text-zinc-950 disabled:opacity-50">{saving ? 'Saving…' : 'Save'}</button></div></form>}
            </section>
        </div>}
    </AppLayout>;
}

function formatValue(row: Row, column: Column, lookups: Record<string, Row[]>) {
    if (column.secret && row[column.key]) return '••••••••';
    if (column.show) return String(lookups[column.key]?.find((item) => item.id === row[column.key])?.[column.show] ?? '');
    const value = row[column.key];
    return typeof value === 'boolean' ? value ? 'Yes' : 'No' : String(value ?? '');
}

function FieldInput({ field, value, lookup }: { field: Field; value: unknown; lookup?: Row[] }) {
    const base = 'w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2.5 text-sm text-zinc-100 outline-none focus:border-teal-500/60';
    return <label className="block space-y-1.5 text-xs font-medium text-zinc-400">{field.label}{field.type === 'textarea' ? <textarea name={field.key} defaultValue={String(value ?? '')} rows={4} required={field.required} className={base} /> : field.api || field.options ? <select name={field.key} defaultValue={String(value ?? '')} required={field.required} className={base}><option value="">Select {field.label.toLowerCase()}</option>{field.api ? lookup?.map((row) => <option key={row.id} value={row.id}>{String(row[field.labelField ?? 'name'] ?? '')}</option>) : field.options?.map((option) => <option key={option} value={option}>{option}</option>)}</select> : field.type === 'checkbox' ? <input name={field.key} type="checkbox" defaultChecked={Boolean(value)} className="ml-2 size-4 accent-teal-400" /> : <input name={field.key} type={field.type ?? 'text'} defaultValue={value == null ? '' : String(value)} required={field.required} className={base} />}</label>;
}

function Action({ children, title, onClick }: { children: string; title: string; onClick: () => void }) {
    return <button type="button" title={title} onClick={onClick} className="rounded-lg border border-zinc-700 bg-zinc-800 p-2 text-zinc-500 transition hover:border-teal-500/30 hover:bg-teal-500/10 hover:text-teal-300">{children}</button>;
}
