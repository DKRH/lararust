import { useEffect, useMemo, useState } from 'react';
import AppLayout from '../../layouts/AppLayout';
import { appsFetch } from '../../lib/api';

type Todo = { id: string; name: string; is_complete: boolean; created_at?: string; updated_at?: string };

export default function Todos() {
    const [todos, setTodos] = useState<Todo[]>([]);
    const [draft, setDraft] = useState('');
    const [search, setSearch] = useState('');
    const [editing, setEditing] = useState<string | null>(null);
    const [editingName, setEditingName] = useState('');
    const [loading, setLoading] = useState(true);
    const [saving, setSaving] = useState(false);
    const [error, setError] = useState('');

    async function load() {
        setLoading(true);
        try {
            const params = new URLSearchParams({ limit: '100' });
            if (search.trim()) params.set('search', search.trim());
            const response = await appsFetch(`/api/c-todos?${params}`);
            if (!response.ok) throw new Error('Could not load tasks');
            setTodos(await response.json() as Todo[]);
            setError('');
        } catch (caught) { setError(caught instanceof Error ? caught.message : 'Could not load tasks'); }
        finally { setLoading(false); }
    }

    useEffect(() => { void load(); }, [search]);

    const remaining = useMemo(() => todos.filter((todo) => !todo.is_complete).length, [todos]);
    const completed = todos.length - remaining;

    async function add(event: React.FormEvent) {
        event.preventDefault();
        const name = draft.trim();
        if (!name || saving) return;
        setSaving(true);
        try {
            const response = await appsFetch('/api/c-todos', { method: 'POST', body: JSON.stringify({ name, is_complete: false }) });
            if (!response.ok) throw new Error('Could not add this task');
            setDraft('');
            await load();
        } catch (caught) { setError(caught instanceof Error ? caught.message : 'Could not add this task'); }
        finally { setSaving(false); }
    }

    async function patchTodo(todo: Todo, values: Partial<Todo>) {
        const response = await appsFetch(`/api/c-todos/${todo.id}`, { method: 'PUT', body: JSON.stringify({ name: values.name ?? todo.name, is_complete: values.is_complete ?? todo.is_complete }) });
        if (!response.ok) { setError('Could not update this task'); return; }
        setTodos((current) => current.map((item) => item.id === todo.id ? { ...item, ...values } : item));
        setEditing(null);
    }

    async function remove(todo: Todo) {
        if (!window.confirm(`Delete “${todo.name}”?`)) return;
        const response = await appsFetch(`/api/c-todos/${todo.id}`, { method: 'DELETE' });
        if (!response.ok) setError('Could not delete this task');
        else setTodos((current) => current.filter((item) => item.id !== todo.id));
    }

    return <AppLayout title="To-Do">
        <div className="mx-auto w-full max-w-4xl">
            <div className="mb-7 flex flex-wrap items-end justify-between gap-4">
                <div><div className="mb-2 text-xs font-semibold uppercase tracking-[0.2em] text-teal-400">Today, one thing at a time</div><h2 className="text-3xl font-semibold tracking-tight text-white">Your tasks</h2><p className="mt-2 text-sm text-zinc-500">Keep the important things moving.</p></div>
                <div className="flex gap-2"><Stat label="Remaining" value={remaining} /><Stat label="Completed" value={completed} /></div>
            </div>
            <form onSubmit={add} className="mb-5 flex gap-2 rounded-2xl border border-zinc-800 bg-zinc-900/70 p-2 shadow-lg shadow-black/10">
                <input value={draft} onChange={(event) => setDraft(event.target.value)} placeholder="Add a task and press Enter…" className="min-w-0 flex-1 bg-transparent px-3 py-2 text-sm text-zinc-100 outline-none placeholder:text-zinc-600" />
                <button disabled={saving || !draft.trim()} className="rounded-xl bg-teal-500 px-5 py-2 text-sm font-semibold text-zinc-950 transition hover:bg-teal-400 disabled:opacity-50">{saving ? 'Adding…' : 'Add task'}</button>
            </form>
            <div className="mb-4 flex flex-wrap items-center justify-between gap-3"><div className="text-xs text-zinc-600">{todos.length} {todos.length === 1 ? 'task' : 'tasks'}</div><input value={search} onChange={(event) => setSearch(event.target.value)} placeholder="Search tasks…" className="w-full max-w-xs rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-sm text-zinc-200 outline-none placeholder:text-zinc-600 focus:border-teal-500/50" /></div>
            {error && <p className="mb-3 rounded-lg border border-red-500/20 bg-red-500/10 px-3 py-2 text-sm text-red-300">{error}</p>}
            <section className="overflow-hidden rounded-2xl border border-zinc-800 bg-zinc-900/50">
                {loading ? <div className="p-12 text-center text-sm text-zinc-600">Loading your tasks…</div> : todos.length === 0 ? <div className="p-12 text-center"><p className="text-sm font-medium text-zinc-400">Nothing on your list yet</p><p className="mt-1 text-xs text-zinc-600">Add a task above to get started.</p></div> : <ul className="divide-y divide-zinc-800/80">{todos.map((todo) => <li key={todo.id} className="group flex items-center gap-3 px-4 py-4 transition hover:bg-zinc-800/30 sm:px-5">
                    <button onClick={() => void patchTodo(todo, { is_complete: !todo.is_complete })} aria-label={todo.is_complete ? 'Mark incomplete' : 'Mark complete'} className={`grid size-5 shrink-0 place-items-center rounded-md border transition ${todo.is_complete ? 'border-teal-400 bg-teal-400 text-zinc-950' : 'border-zinc-600 hover:border-teal-400'}`}>{todo.is_complete && '✓'}</button>
                    {editing === todo.id ? <form className="flex min-w-0 flex-1 gap-2" onSubmit={(event) => { event.preventDefault(); void patchTodo(todo, { name: editingName.trim() }); }}><input autoFocus value={editingName} onChange={(event) => setEditingName(event.target.value)} className="min-w-0 flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-white outline-none focus:border-teal-500" /><button className="text-xs font-semibold text-teal-300">Save</button><button type="button" onClick={() => setEditing(null)} className="text-xs text-zinc-500">Cancel</button></form> : <div className="min-w-0 flex-1"><p className={`truncate text-sm ${todo.is_complete ? 'text-zinc-600 line-through' : 'text-zinc-200'}`}>{todo.name}</p><p className="mt-1 text-[11px] text-zinc-600">{todo.updated_at ? new Intl.DateTimeFormat('en', { dateStyle: 'medium' }).format(new Date(todo.updated_at)) : ''}</p></div>}
                    <div className="flex gap-1 opacity-60 transition group-hover:opacity-100"><button onClick={() => { setEditing(todo.id); setEditingName(todo.name); }} className="rounded-lg p-2 text-zinc-500 hover:bg-zinc-800 hover:text-amber-300" title="Edit">✎</button><button onClick={() => void remove(todo)} className="rounded-lg p-2 text-zinc-500 hover:bg-red-500/10 hover:text-red-300" title="Delete">×</button></div>
                </li>)}</ul>}
            </section>
        </div>
    </AppLayout>;
}

function Stat({ label, value }: { label: string; value: number }) {
    return <div className="min-w-20 rounded-xl border border-zinc-800 bg-zinc-900 px-3 py-2 text-center"><p className="text-lg font-semibold text-white">{value}</p><p className="text-[10px] uppercase tracking-wider text-zinc-600">{label}</p></div>;
}
