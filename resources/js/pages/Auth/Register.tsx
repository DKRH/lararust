import { Form, Link } from '@inertiajs/react';
import AuthShell from '../../components/AuthShell';
import FormField from '../../components/FormField';

export default function Register() {
    return (
        <AuthShell title="Create your account" description="A few details and you’ll be ready to get started.">
            <Form action="/register" method="post" className="space-y-5">
                {({ errors, processing }) => (
                    <>
                        <FormField label="Name" name="name" type="text" autoComplete="name" placeholder="Your name" required error={errors.name} />
                        <FormField label="Email address" name="email" type="email" autoComplete="email" placeholder="you@example.com" required error={errors.email} />
                        <FormField label="Password" name="password" type="password" autoComplete="new-password" placeholder="At least 8 characters" required error={errors.password} />
                        <FormField label="Confirm password" name="password_confirmation" type="password" autoComplete="new-password" placeholder="Enter it again" required error={errors.password_confirmation} />
                        <button disabled={processing} className="w-full rounded-xl bg-emerald-900 px-4 py-3 text-sm font-semibold text-white transition hover:bg-emerald-800 disabled:opacity-60">
                            {processing ? 'Creating account…' : 'Create account'}
                        </button>
                        <p className="text-center text-sm text-stone-500">
                            Already registered? <Link href="/login" className="font-semibold text-emerald-900 hover:underline">Sign in</Link>
                        </p>
                    </>
                )}
            </Form>
        </AuthShell>
    );
}
