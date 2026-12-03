import { Link } from '@inertiajs/react';
import AppLayout from '../layouts/AppLayout';

const apps = [
    { name: 'PassBank', desc: 'Securely store and manage passwords and sensitive information.', href: '/b-passbank', icon: '◈', beta: false },
    { name: 'To-Do', desc: 'Manage tasks and daily activities.', href: '/c-todo', icon: '☑', beta: false },
    { name: 'Notes', desc: 'Create and organize your notes.', href: '/d-note', icon: '▤', beta: false },
    { name: 'URL Shortener', desc: 'Create, manage, and share shortened URLs.', href: '/e-url-shortener', icon: '↗', beta: true },
    { name: 'Entertainment Tracker', desc: 'Track movies, shows, and other entertainment.', href: '/h-entertainment', icon: '▣', beta: false },
    { name: 'Gacha', desc: 'Pull items and keep track of your pity.', href: '/n-gacha', icon: '✦', beta: true },
    { name: 'Characters', desc: 'Browse and manage the character database.', href: '/k/char', icon: '♙', beta: false },
    { name: 'Universes', desc: 'Manage game and story universes.', href: '/k/universe', icon: '◎', beta: false },
    { name: 'Attributes', desc: 'Manage character attributes.', href: '/k/attribute', icon: '◇', beta: false },
];

export default function Dashboard() {
    return (
        <AppLayout title="Dashboard">
            <div className="mx-auto max-w-7xl">
                <div className="mb-8 flex items-center gap-3">
                    <div className="grid size-10 place-items-center rounded-xl border border-teal-500/20 bg-teal-500/10 text-lg text-teal-400">▦</div>
                    <div><h2 className="text-2xl font-semibold tracking-tight text-white">Dashboard</h2><p className="mt-0.5 text-sm text-zinc-500">Select an application to continue</p></div>
                </div>
                <div className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-6">
                    {apps.map((app) => <Link key={app.href} href={app.href} className="group relative flex aspect-square flex-col justify-between overflow-hidden rounded-2xl border border-zinc-800 bg-zinc-900/70 p-4 transition hover:-translate-y-0.5 hover:border-zinc-700 hover:bg-zinc-900 hover:shadow-xl hover:shadow-black/20 sm:p-5">
                        <div className="flex items-start justify-between"><span className="grid size-10 place-items-center rounded-xl border border-teal-500/20 bg-teal-500/10 text-xl text-teal-300">{app.icon}</span>{app.beta && <span className="rounded-md border border-amber-500/20 bg-amber-500/10 px-2 py-1 text-[9px] font-bold uppercase tracking-wider text-amber-400">Beta</span>}</div>
                        <div><h3 className="text-sm font-semibold text-white sm:text-base">{app.name}</h3><p className="mt-1 line-clamp-3 text-[11px] leading-4 text-zinc-500 sm:text-xs">{app.desc}</p></div>
                        <span className="absolute bottom-4 right-4 translate-x-1 text-zinc-700 opacity-0 transition group-hover:translate-x-0 group-hover:opacity-100">↗</span>
                    </Link>)}
                </div>
                <section className="mt-8 rounded-2xl border border-zinc-800 bg-zinc-900/50 p-5 sm:p-6">
                    <h3 className="text-sm font-semibold text-zinc-200">Reference pages</h3>
                    <div className="mt-4 flex flex-wrap gap-2">{[['Entertainment types', '/h-entertainment/types'], ['Gacha banners', '/n-gacha/banners'], ['Gacha items', '/n-gacha/items']].map(([label, href]) => <Link key={href} href={href} className="rounded-lg border border-zinc-800 bg-zinc-950 px-3 py-2 text-xs text-zinc-400 transition hover:border-teal-500/30 hover:text-teal-300">{label}</Link>)}</div>
                </section>
            </div>
        </AppLayout>
    );
}
