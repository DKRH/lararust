import { Form, Link } from '@inertiajs/react';
import AuthShell from '../../components/AuthShell';
import FormField from '../../components/FormField';

export default function ChangePassword() {
    return (
        <AuthShell title="Change password" description="Choose a new password for your account.">
            <Form action="/password" method="put" className="space-y-5">
                {({ errors, processing }) => (
                    <>
                        <FormField label="Current password" name="current_password" type="password" autoComplete="current-password" required error={errors.current_password} />
                        <FormField label="New password" name="password" type="password" autoComplete="new-password" required error={errors.password} />
                        <FormField label="Confirm new password" name="password_confirmation" type="password" autoComplete="new-password" required error={errors.password_confirmation} />
                        <button disabled={processing} className="w-full rounded-xl bg-emerald-900 px-4 py-3 text-sm font-semibold text-white hover:bg-emerald-800 disabled:opacity-60">
                            {processing ? 'Updating…' : 'Update password'}
                        </button>
                        <p className="text-center text-sm"><Link href="/dashboard" className="font-semibold text-emerald-900 hover:underline">Back to dashboard</Link></p>
                    </>
                )}
            </Form>
        </AuthShell>
    );
}
