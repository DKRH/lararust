import { Form, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

type User = { id: string; name: string; email: string };
type Role = { id: string; name: string; description: string | null };
type Permission = { id: string; name: string; description: string | null };
type Assignment = { user_id: string; role_id: string };
type PermissionRole = { permission_id: string; role_id: string };
type PermissionUser = { permission_id: string; user_id: string };

type Props = {
    users: User[];
    roles: Role[];
    permissions: Permission[];
    user_roles: Assignment[];
    role_permissions: PermissionRole[];
    user_permissions: PermissionUser[];
};

export default function AdminIndex({ users, roles, permissions, user_roles, role_permissions, user_permissions }: Props) {
    return (
        <main className="min-h-screen bg-[#f5f4f0] text-stone-900">
            <header className="border-b border-stone-200 bg-white">
                <div className="mx-auto flex max-w-6xl items-center justify-between px-6 py-5">
                    <Link href="/dashboard" className="font-semibold">← Dashboard</Link>
                    <span className="text-sm font-medium text-stone-500">Administration</span>
                </div>
            </header>
            <div className="mx-auto max-w-6xl space-y-10 px-6 py-12">
                <div><p className="text-sm font-semibold uppercase tracking-[0.2em] text-emerald-800">Access control</p><h1 className="mt-3 text-4xl font-semibold tracking-tight">Users, roles & permissions</h1><p className="mt-3 text-stone-500">Manage role membership and grant individual permissions.</p></div>

                <section className="grid gap-6 lg:grid-cols-2">
                    <AccessList title="Roles" items={roles} action="/admin/roles" placeholder="e.g. editor" />
                    <AccessList title="Permissions" items={permissions} action="/admin/permissions" placeholder="e.g. reports.view" />
                </section>

                <section className="space-y-4">
                    <div><h2 className="text-2xl font-semibold">Users</h2><p className="mt-1 text-sm text-stone-500">Assign roles and individual permissions to each account.</p></div>
                    {users.map((user) => (
                        <article key={user.id} className="rounded-2xl border border-stone-200 bg-white p-6">
                            <div className="flex flex-wrap items-start justify-between gap-3">
                                <div><h3 className="text-lg font-semibold">{user.name}</h3><p className="text-sm text-stone-500">{user.email}</p></div>
                                <span className="rounded-full bg-stone-100 px-3 py-1 text-xs text-stone-500">{user.id}</span>
                            </div>
                            <div className="mt-6 grid gap-6 md:grid-cols-2">
                                <div><h4 className="mb-3 text-sm font-semibold">Roles</h4><div className="space-y-2">{roles.map((role) => <AssignmentToggle key={role.id} label={role.name} enabled={user_roles.some((item) => item.user_id === user.id && item.role_id === role.id)} action="/admin/user-roles" values={{ user_id: user.id, role_id: role.id }} />)}</div></div>
                                <div><h4 className="mb-3 text-sm font-semibold">Individual permissions</h4><div className="space-y-2">{permissions.map((permission) => <AssignmentToggle key={permission.id} label={permission.name} enabled={user_permissions.some((item) => item.user_id === user.id && item.permission_id === permission.id)} action="/admin/user-permissions" values={{ user_id: user.id, permission_id: permission.id }} />)}</div></div>
                            </div>
                        </article>
                    ))}
                </section>

                <section className="rounded-2xl border border-stone-200 bg-white p-6">
                    <h2 className="text-2xl font-semibold">Role permissions</h2>
                    <p className="mt-1 text-sm text-stone-500">Permissions assigned to a role are inherited by its users.</p>
                    <div className="mt-5 space-y-6">
                        {roles.map((role) => <div key={role.id} className="grid gap-3 border-t border-stone-100 pt-4 sm:grid-cols-[12rem_1fr]"><h3 className="font-semibold">{role.name}</h3><div className="grid gap-2 sm:grid-cols-2">{permissions.map((permission) => <AssignmentToggle key={permission.id} label={permission.name} enabled={role_permissions.some((item) => item.role_id === role.id && item.permission_id === permission.id)} action="/admin/role-permissions" values={{ role_id: role.id, permission_id: permission.id }} />)}</div></div>)}
                    </div>
                </section>
            </div>
        </main>
    );
}

function AccessList({ title, items, action, placeholder }: { title: string; items: { id: string; name: string; description: string | null }[]; action: string; placeholder: string }) {
    return (
        <section className="rounded-2xl border border-stone-200 bg-white p-6">
            <h2 className="text-xl font-semibold">{title}</h2>
            <div className="my-4 space-y-2">{items.map((item) => <div key={item.id} className="rounded-xl bg-stone-50 px-4 py-3"><p className="font-medium">{item.name}</p>{item.description && <p className="mt-1 text-xs text-stone-500">{item.description}</p>}</div>)}</div>
            <Form action={action} method="post" className="flex gap-2">
                {({ errors, processing }) => <><input name="name" placeholder={placeholder} required className="min-w-0 flex-1 rounded-xl border border-stone-200 px-3 py-2 text-sm outline-none focus:border-emerald-700" /><input name="description" placeholder="Description (optional)" className="min-w-0 flex-1 rounded-xl border border-stone-200 px-3 py-2 text-sm outline-none focus:border-emerald-700" /><button disabled={processing} className="rounded-xl bg-emerald-900 px-4 py-2 text-sm font-semibold text-white">Add</button>{Object.values(errors).length > 0 && <span className="sr-only">{Object.values(errors).join(' ')}</span>}</>}
            </Form>
        </section>
    );
}

function AssignmentToggle({ label, enabled, action, values }: { label: string; enabled: boolean; action: string; values: Record<string, string> }) {
    const hiddenFields: ReactNode[] = Object.entries(values).map(([name, value]) => <input key={name} type="hidden" name={name} value={value} />);
    return (
        <Form action={action} method="put" className="flex items-center justify-between gap-3 rounded-lg bg-stone-50 px-3 py-2">
            {({ processing }) => <>{hiddenFields}<input type="hidden" name="enabled" value={enabled ? 'false' : 'true'} /><span className="text-sm text-stone-700">{label}</span><button disabled={processing} className={`rounded-lg px-3 py-1 text-xs font-semibold ${enabled ? 'bg-emerald-100 text-emerald-900' : 'bg-white text-stone-600 ring-1 ring-stone-200'}`}>{enabled ? 'Assigned · remove' : 'Add'}</button></>}
        </Form>
    );
}
