import { Form, Link } from '@inertiajs/react';
import AuthShell from '../../components/AuthShell';
import FormField from '../../components/FormField';

export default function Login() {
    return (
        <AuthShell title="Sign in" description="Welcome back. Enter your details to access your workspace.">
            <Form action="/login" method="post" className="space-y-5">
                {({ errors, processing }) => (
                    <>
                        <FormField label="Email address" name="email" type="email" autoComplete="email" placeholder="you@example.com" required error={errors.email} />
                        <FormField label="Password" name="password" type="password" autoComplete="current-password" placeholder="Your password" required error={errors.password} />
                        <label className="flex items-center gap-2 text-sm text-stone-600">
                            <input name="remember" type="checkbox" value="1" className="size-4 rounded border-stone-300 accent-emerald-800" />
                            Remember me
                        </label>
                        <button disabled={processing} className="w-full rounded-xl bg-emerald-900 px-4 py-3 text-sm font-semibold text-white transition hover:bg-emerald-800 disabled:opacity-60">
                            {processing ? 'Signing in…' : 'Sign in'}
                        </button>
                        <p className="text-center text-sm text-stone-500">
                            New here? <Link href="/register" className="font-semibold text-emerald-900 hover:underline">Create an account</Link>
                        </p>
                    </>
                )}
            </Form>
        </AuthShell>
    );
}
