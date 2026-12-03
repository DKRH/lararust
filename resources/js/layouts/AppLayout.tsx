import { useState, type ReactNode } from 'react';
import { Form, Link, usePage } from '@inertiajs/react';

const nav = [
    ['Dashboard', '/dashboard'], ['PassBank', '/b-passbank'], ['To-Do', '/c-todo'],
    ['Notes', '/d-note'], ['URL Shortener', '/e-url-shortener'],
    ['Entertainment', '/h-entertainment'], ['Gacha', '/n-gacha'],
    ['Universes', '/k/universe'], ['Characters', '/k/char'], ['Attributes', '/k/attribute'],
];

export default function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const [profileOpen, setProfileOpen] = useState(false);
    const { props } = usePage<{ auth?: { user?: { name: string; email: string } | null }; can_admin?: boolean }>();
    const user = props.auth?.user;

    return (
        <div className="flex h-screen flex-col overflow-hidden bg-zinc-950 text-zinc-100">
            <header className="z-30 flex shrink-0 items-center justify-between border-b border-zinc-800 bg-zinc-900/90 px-4 py-3 shadow-lg shadow-black/10 backdrop-blur-xl sm:px-6">
                <Link href="/dashboard" className="flex items-center gap-3">
                    <span className="grid size-9 place-items-center rounded-xl border border-teal-500/20 bg-teal-500/10 text-sm font-bold text-teal-400">D</span>
                    <span className="hidden text-sm font-semibold tracking-wide text-white sm:inline">DKRH APPS</span>
                </Link>
                <h1 className="max-w-[45vw] truncate text-sm font-semibold text-white sm:text-base">{title}</h1>
                <div className="relative">
                    <button onClick={() => setProfileOpen(!profileOpen)} className="flex items-center gap-2 rounded-lg border border-zinc-700 bg-zinc-900 px-3 py-2 text-sm text-zinc-300 hover:border-zinc-600 hover:bg-zinc-800">
                        <span className="grid size-6 place-items-center rounded-full bg-teal-500/10 text-[10px] font-bold text-teal-400">{user?.name?.[0]?.toUpperCase() ?? 'U'}</span>
                        <span className="hidden sm:inline">{user?.name ?? 'Profile'}</span>
                        <span className="text-zinc-500">⌄</span>
                    </button>
                    {profileOpen && <div className="absolute right-0 top-full z-50 mt-2 w-56 overflow-hidden rounded-xl border border-zinc-800 bg-zinc-900 shadow-2xl">
                        <div className="border-b border-zinc-800 px-4 py-3"><p className="text-xs text-zinc-500">Signed in as</p><p className="mt-1 truncate text-sm text-zinc-200">{user?.email}</p></div>
                        <div className="p-1.5"><Link href="/password" className="block rounded-lg px-3 py-2 text-sm text-zinc-300 hover:bg-zinc-800">Change password</Link>{props.can_admin && <Link href="/admin" className="block rounded-lg px-3 py-2 text-sm text-zinc-300 hover:bg-zinc-800">Administration</Link>}<Form action="/logout" method="post">{({ processing }) => <button disabled={processing} className="w-full rounded-lg px-3 py-2 text-left text-sm text-red-400 hover:bg-red-500/10">Sign out</button>}</Form></div>
                    </div>}
                </div>
            </header>
            <div className="flex min-h-0 flex-1">
                <aside className="hidden w-56 shrink-0 overflow-y-auto border-r border-zinc-800/70 bg-zinc-950 p-3 lg:block">
                    <p className="mb-2 px-3 text-[10px] font-semibold uppercase tracking-widest text-zinc-600">Workspace</p>
                    <nav className="space-y-1">{nav.map(([label, href]) => <Link key={href} href={href} className={`block rounded-xl px-3 py-2.5 text-sm transition ${currentPath() === href ? 'bg-teal-500/10 text-teal-300' : 'text-zinc-500 hover:bg-zinc-900 hover:text-zinc-200'}`}>{label}</Link>)}
                        <details className="group rounded-xl text-sm text-zinc-500"><summary className="cursor-pointer rounded-xl px-3 py-2.5 hover:bg-zinc-900 hover:text-zinc-200">Entertainment types</summary><Link href="/h-entertainment/types" className="block py-2 pl-7 text-xs hover:text-teal-300">Manage types</Link></details>
                        <details className="group rounded-xl text-sm text-zinc-500"><summary className="cursor-pointer rounded-xl px-3 py-2.5 hover:bg-zinc-900 hover:text-zinc-200">Gacha tools</summary><Link href="/n-gacha/banners" className="block py-2 pl-7 text-xs hover:text-teal-300">Banners</Link><Link href="/n-gacha/items" className="block py-2 pl-7 text-xs hover:text-teal-300">Items</Link></details>
                    </nav>
                </aside>
                <main className="app-scroll min-h-0 min-w-0 flex-1 overflow-y-auto p-4 sm:p-6">{children}</main>
            </div>
            <footer className="shrink-0 border-t border-zinc-800 bg-zinc-900/80 px-6 py-2 text-center text-xs text-zinc-600">© {new Date().getFullYear()} DKRH</footer>
        </div>
    );
}

function currentPath() {
    return typeof window === 'undefined' ? '' : window.location.pathname;
}
