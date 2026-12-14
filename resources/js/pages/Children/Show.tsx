import { Form, Link, router } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import StandingBadge from '../../components/StandingBadge';
import ToyCombobox from '../../components/ToyCombobox';
import AppLayout from '../../layouts/AppLayout';
import { ageOf, formatAddress, fullName, genderLabels, type Child, type Present, type Toy } from '../../types/child';

interface Props {
    child: Child & { presents: (Present & { toy: Toy })[] };
    toys: string[];
}

export default function Show({ child, toys }: Props) {
    const [wishFormKey, setWishFormKey] = useState(0);
    const wanted = new Set(child.presents.map((present) => present.toy.name));
    const available = toys.filter((toy) => !wanted.has(toy));

    const remove = () => {
        if (confirm(`Remove ${fullName(child)} from the list?`)) {
            router.delete(`/children/${child.id}`);
        }
    };

    return (
        <AppLayout title={fullName(child)}>
            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex items-center gap-3">
                    <h1 className="text-2xl font-semibold">{fullName(child)}</h1>
                    <StandingBadge standing={child.standing} />
                </div>
                <div className="flex gap-2">
                    <Link
                        href={`/children/${child.id}/edit`}
                        className="rounded-md border border-stone-300 px-4 py-2 text-sm font-medium hover:bg-stone-100 dark:border-stone-700 dark:hover:bg-stone-800"
                    >
                        Edit
                    </Link>
                    <button
                        type="button"
                        onClick={remove}
                        className="rounded-md border border-red-300 px-4 py-2 text-sm font-medium text-red-700 hover:bg-red-50 dark:border-red-800 dark:text-red-300 dark:hover:bg-red-950"
                    >
                        Remove
                    </button>
                </div>
            </div>

            <dl className="grid gap-4 rounded-lg border border-stone-200 bg-white p-6 text-sm sm:grid-cols-2 dark:border-stone-800 dark:bg-stone-900">
                <Detail label="Date of birth">
                    {child.date_of_birth} (age {ageOf(child)})
                </Detail>
                <Detail label="Gender">{genderLabels[child.gender]}</Detail>
                <Detail label="Address">
                    {formatAddress(child).map((line) => (
                        <span key={line} className="block">
                            {line}
                        </span>
                    ))}
                </Detail>
            </dl>

            <section className="flex flex-col gap-4 rounded-lg border border-stone-200 bg-white p-6 dark:border-stone-800 dark:bg-stone-900">
                <h2 className="text-lg font-semibold">Wish list</h2>

                {child.presents.length === 0 ? (
                    <p className="text-sm text-stone-500">No presents requested yet.</p>
                ) : (
                    <ul className="divide-y divide-stone-100 dark:divide-stone-800">
                        {child.presents.map((present) => (
                            <li key={present.id} className="flex items-start justify-between gap-4 py-3">
                                <div>
                                    <Link href={`/toys/${present.toy.id}`} className="font-medium hover:underline">
                                        {present.toy.name}
                                    </Link>
                                    {present.notes && <p className="text-sm text-stone-500">{present.notes}</p>}
                                </div>
                                <Link
                                    href={`/presents/${present.id}`}
                                    method="delete"
                                    as="button"
                                    preserveScroll
                                    className="text-sm text-red-700 hover:underline dark:text-red-300"
                                >
                                    Remove
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}

                <Form
                    action={`/children/${child.id}/presents`}
                    method="post"
                    resetOnSuccess
                    onSuccess={() => setWishFormKey((key) => key + 1)}
                    transform={(data) => ({ ...data, toy: catalogueName(toys, String(data.toy ?? '')) })}
                    options={{ preserveScroll: true }}
                    className="flex flex-col gap-3 border-t border-stone-100 pt-4 sm:flex-row sm:items-start dark:border-stone-800"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="flex grow flex-col gap-1">
                                <ToyCombobox key={wishFormKey} name="toy" toys={available} invalid={!!errors.toy} />
                                {errors.toy && <p className="text-sm text-red-600">{errors.toy}</p>}
                            </div>
                            <div className="flex grow flex-col gap-1">
                                <input
                                    name="notes"
                                    placeholder="Notes (optional)"
                                    aria-label="Notes"
                                    className="rounded-md border border-stone-300 bg-white px-3 py-2 text-sm dark:border-stone-700 dark:bg-stone-900"
                                />
                                {errors.notes && <p className="text-sm text-red-600">{errors.notes}</p>}
                            </div>
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-red-700 px-4 py-2 text-sm font-medium text-white hover:bg-red-800 disabled:opacity-50"
                            >
                                Add present
                            </button>
                        </>
                    )}
                </Form>
            </section>
        </AppLayout>
    );
}

// Reuse the catalogue's spelling so "kite" doesn't become a second "Kite"...
function catalogueName(toys: string[], typed: string): string {
    const name = typed.trim();

    return toys.find((toy) => toy.toLowerCase() === name.toLowerCase()) ?? name;
}

function Detail({ label, children }: { label: string; children: ReactNode }) {
    return (
        <div>
            <dt className="text-stone-500">{label}</dt>
            <dd className="mt-1 font-medium">{children}</dd>
        </div>
    );
}
