import type { InputHTMLAttributes } from 'react';

type Props = InputHTMLAttributes<HTMLInputElement> & {
    label: string;
    error?: string;
};

export default function FormField({ label, error, className = '', ...props }: Props) {
    return (
        <label className="block space-y-2 text-sm font-medium text-stone-700">
            {label}
            <input
                {...props}
                className={`w-full rounded-xl border border-stone-200 bg-white px-4 py-3 text-stone-900 outline-none transition placeholder:text-stone-400 focus:border-emerald-700 focus:ring-4 focus:ring-emerald-900/10 ${className}`}
            />
            {error && <span className="block text-xs font-normal text-rose-600">{error}</span>}
        </label>
    );
}
