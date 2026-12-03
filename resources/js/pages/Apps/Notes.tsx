import { useCallback, useEffect, useState } from 'react';
import AppLayout from '../../layouts/AppLayout';
import { appsFetch } from '../../lib/api';

type Note = { id: string; title: string; content?: string | null; color: string; is_pinned: boolean; is_archived: boolean; is_trashed: boolean; updated_at: string };
type Label = { id: string; name: string };
type Assignment = { note_id: string; label_id: string };
const colors = ['bg-zinc-900', 'bg-amber-950/50', 'bg-emerald-950/50', 'bg-sky-950/50', 'bg-violet-950/50', 'bg-rose-950/50'];

export default function Notes() {
    const [notes, setNotes] = useState<Note[]>([]); const [labels, setLabels] = useState<Label[]>([]); const [links, setLinks] = useState<Assignment[]>([]);
    const [view, setView] = useState('notes'); const [search, setSearch] = useState(''); const [selectedLabel, setSelectedLabel] = useState('');
    const [editing, setEditing] = useState<Note | null>(null); const [busy, setBusy] = useState(false); const [error, setError] = useState('');
    const load = useCallback(async () => {
        try {
            const params = new URLSearchParams({ view, limit: '100' }); if (search.trim()) params.set('search', search.trim());
            const [n, l, a] = await Promise.all([appsFetch(`/api/d-notes?${params}`), appsFetch('/api/d-notes/labels'), appsFetch('/api/d-notes/assignments')]);
            if (!n.ok || !l.ok || !a.ok) throw new Error('Could not load notes');
            setNotes(await n.json() as Note[]); setLabels(await l.json() as Label[]); setLinks(await a.json() as Assignment[]); setError('');
        } catch (e) { setError(e instanceof Error ? e.message : 'Could not load notes'); }
    }, [view, search]);
    useEffect(() => { void load(); }, [load]);
    const visible = notes.filter((note) => !selectedLabel || links.some((link) => link.note_id === note.id && link.label_id === selectedLabel));
    async function save(event: React.FormEvent<HTMLFormElement>) {
        event.preventDefault(); if (!editing) return; setBusy(true); const form = new FormData(event.currentTarget);
        const payload = { title: String(form.get('title') ?? ''), content: String(form.get('content') ?? ''), color: String(form.get('color') ?? colors[0]) };
        const response = await appsFetch(editing.id ? `/api/d-notes/${editing.id}` : '/api/d-notes', { method: editing.id ? 'PUT' : 'POST', body: JSON.stringify(payload) });
        if (!response.ok) setError('Could not save note'); else { setEditing(null); await load(); } setBusy(false);
    }
    async function action(note: Note, path: string, method = 'PATCH') { const response = await appsFetch(`/api/d-notes/${note.id}${path}`, { method }); if (!response.ok) setError('Could not update note'); else await load(); }
    async function addLabel() { const name = window.prompt('Label name'); if (!name?.trim()) return; const response = await appsFetch('/api/d-notes/labels', { method: 'POST', body: JSON.stringify({ name: name.trim() }) }); if (!response.ok) setError('Could not create label'); else await load(); }
    async function toggleLabel(note: Note, label: Label) {
        const assigned = links.some((link) => link.note_id === note.id && link.label_id === label.id);
        const response = await appsFetch(`/api/d-notes/${note.id}/labels`, { method: assigned ? 'DELETE' : 'POST', body: JSON.stringify({ label_id: label.id }) });
        if (!response.ok) setError('Could not update labels'); else await load();
    }
    return <AppLayout title="Notes">
        <div className="flex h-full min-h-[35rem] gap-5">
            <aside className="hidden w-48 shrink-0 space-y-1 border-r border-zinc-800 pr-4 md:block">
                <p className="mb-3 px-3 text-[10px] font-semibold uppercase tracking-[.2em] text-zinc-600">Workspace</p>
                {[['notes','All notes'],['archive','Archive'],['trash','Trash']].map(([id,name]) => <button key={id} onClick={() => { setView(id); setSelectedLabel(''); }} className={`flex w-full items-center justify-between rounded-lg px-3 py-2.5 text-left text-sm ${view === id ? 'bg-teal-500/10 text-teal-300' : 'text-zinc-400 hover:bg-zinc-900'}`}><span>{name}</span><span className="text-xs text-zinc-600">{id === view ? notes.length : ''}</span></button>)}
                <div className="mt-7 flex items-center justify-between px-3"><p className="text-[10px] font-semibold uppercase tracking-[.2em] text-zinc-600">Labels</p><button onClick={() => void addLabel()} className="text-zinc-500 hover:text-teal-300">＋</button></div>
                {labels.map((label) => <div key={label.id} className="flex items-center gap-1"><button onClick={() => setSelectedLabel(selectedLabel === label.id ? '' : label.id)} className={`min-w-0 flex-1 truncate rounded-lg px-3 py-2 text-left text-sm ${selectedLabel === label.id ? 'text-teal-300' : 'text-zinc-500 hover:text-zinc-200'}`}>◇ {label.name}</button><button title="Delete label" onClick={async () => { if (confirm(`Delete label ${label.name}?`)) { await appsFetch(`/api/d-notes/labels/${label.id}`, { method: 'DELETE' }); await load(); } }} className="px-2 text-zinc-700 hover:text-red-300">×</button></div>)}
            </aside>
            <section className="flex min-w-0 flex-1 flex-col">
                <header className="mb-5 flex flex-wrap items-center justify-between gap-3"><div><h2 className="text-2xl font-semibold text-white">{view === 'notes' ? 'Your notes' : view === 'archive' ? 'Archived notes' : 'Trash'}</h2><p className="mt-1 text-sm text-zinc-500">Capture thoughts and keep them close.</p></div><button onClick={() => setEditing({ id: '', title: '', content: '', color: colors[0], is_pinned: false, is_archived: false, is_trashed: false, updated_at: '' })} className="rounded-xl bg-teal-500 px-4 py-2.5 text-sm font-semibold text-zinc-950 hover:bg-teal-400">＋ New note</button></header>
                <div className="mb-5 flex gap-3"><input value={search} onChange={(e) => setSearch(e.target.value)} placeholder="Search notes…" className="min-w-0 flex-1 rounded-xl border border-zinc-800 bg-zinc-900 px-4 py-2.5 text-sm text-white outline-none focus:border-teal-500/50"/><select value={selectedLabel} onChange={(e) => setSelectedLabel(e.target.value)} className="rounded-xl border border-zinc-800 bg-zinc-900 px-3 text-sm text-zinc-300"><option value="">All labels</option>{labels.map((l) => <option key={l.id} value={l.id}>{l.name}</option>)}</select></div>
                {error && <p className="mb-4 rounded-lg border border-red-500/20 bg-red-500/10 p-3 text-sm text-red-300">{error}</p>}
                {!visible.length ? <div className="grid flex-1 place-items-center rounded-2xl border border-dashed border-zinc-800 text-sm text-zinc-600">No notes to show</div> : <div className="grid content-start gap-4 sm:grid-cols-2 xl:grid-cols-3">{visible.map((note) => <article key={note.id} className={`group rounded-2xl border border-zinc-800 p-4 shadow-lg shadow-black/10 ${note.color || colors[0]}`}>
                    <div className="mb-3 flex items-start justify-between gap-3"><button onClick={() => setEditing(note)} className="min-w-0 flex-1 text-left"><h3 className="truncate font-semibold text-zinc-100">{note.title || 'Untitled'}</h3></button><div className="flex gap-1"><button title="Pin" onClick={() => void action(note, '/pin')} className={`rounded p-1 ${note.is_pinned ? 'text-amber-300' : 'text-zinc-600 hover:text-zinc-200'}`}>⌖</button><button title="Archive" onClick={() => void action(note, '/archive')} className="rounded p-1 text-zinc-600 hover:text-zinc-200">▣</button><button title={view === 'trash' ? 'Delete forever' : 'Move to trash'} onClick={() => void action(note, view === 'trash' ? '/forever' : '', 'DELETE')} className="rounded p-1 text-zinc-600 hover:text-red-300">×</button>{view === 'trash' && <button title="Restore" onClick={() => void action(note, '/restore', 'POST')} className="rounded p-1 text-zinc-600 hover:text-teal-300">↶</button>}</div></div>
                    <button onClick={() => setEditing(note)} className="block min-h-20 w-full whitespace-pre-wrap text-left text-sm leading-6 text-zinc-400">{note.content || <span className="italic text-zinc-700">Empty note</span>}</button>
                    <footer className="mt-4 flex items-center justify-between border-t border-white/5 pt-3"><span className="text-[10px] text-zinc-600">{note.updated_at ? new Date(note.updated_at).toLocaleDateString() : ''}</span><div className="flex gap-1">{labels.map((label) => <button key={label.id} onClick={() => void toggleLabel(note,label)} title={label.name} className={`size-2 rounded-full ${links.some((x) => x.note_id === note.id && x.label_id === label.id) ? 'bg-teal-400' : 'bg-zinc-700 hover:bg-zinc-500'}`} />)}</div></footer>
                </article>)}</div>}
            </section>
        </div>
        {editing && <div className="fixed inset-0 z-50 grid place-items-center bg-black/75 p-4" onMouseDown={(e) => { if (e.target === e.currentTarget) setEditing(null); }}><form onSubmit={save} className={`w-full max-w-2xl rounded-2xl border border-zinc-700 p-5 shadow-2xl ${editing.color || colors[0]}`}><div className="mb-4 flex justify-between"><h3 className="font-semibold text-white">{editing.id ? 'Edit note' : 'New note'}</h3><button type="button" onClick={() => setEditing(null)} className="text-zinc-500">×</button></div><input name="title" defaultValue={editing.title} placeholder="Title" className="mb-3 w-full bg-transparent text-xl font-semibold text-white outline-none placeholder:text-zinc-600"/><textarea name="content" defaultValue={editing.content ?? ''} placeholder="Write your note…" rows={12} className="w-full resize-y bg-transparent text-sm leading-6 text-zinc-200 outline-none placeholder:text-zinc-600"/><div className="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-white/10 pt-4"><div className="flex gap-2">{colors.map((color) => <label key={color} className={`size-6 cursor-pointer rounded-full border ${color} ${editing.color === color ? 'border-teal-300 ring-2 ring-teal-300/20' : 'border-zinc-700'}`}><input type="radio" name="color" value={color} defaultChecked={editing.color === color} className="sr-only" onChange={() => setEditing({ ...editing, color })}/></label>)}</div><div className="flex gap-2"><button type="button" onClick={() => setEditing(null)} className="rounded-lg px-4 py-2 text-sm text-zinc-400">Cancel</button><button disabled={busy} className="rounded-lg bg-teal-500 px-4 py-2 text-sm font-semibold text-zinc-950">{busy ? 'Saving…' : 'Save note'}</button></div></div></form></div>}
    </AppLayout>;
}
