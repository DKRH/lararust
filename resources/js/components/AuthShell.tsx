import type { ReactNode } from 'react';
import { Link } from '@inertiajs/react';

export default function AuthShell({
    title,
    description,
    children,
}: {
    title: string;
    description: string;
    children: ReactNode;
}) {
    return (
        <main className="flex min-h-screen items-center justify-center bg-[#f5f4f0] px-6 py-12 text-stone-900">
            <section className="w-full max-w-md">
                <Link href="/" className="mb-10 inline-flex items-center gap-3 text-sm font-semibold tracking-wide">
                    <span className="grid size-9 place-items-center rounded-xl bg-emerald-900 text-white">L</span>
                    LARAVEL FOR RUST
                </Link>
                <div className="rounded-3xl border border-stone-200 bg-white p-8 shadow-sm sm:p-10">
                    <p className="mb-3 text-xs font-semibold uppercase tracking-[0.2em] text-emerald-800">Welcome</p>
                    <h1 className="text-3xl font-semibold tracking-tight">{title}</h1>
                    <p className="mt-2 text-sm leading-6 text-stone-500">{description}</p>
                    <div className="mt-8">{children}</div>
                </div>
                <p className="mt-6 text-center text-xs text-stone-400">A calm place to get things done.</p>
            </section>
        </main>
    );
}
