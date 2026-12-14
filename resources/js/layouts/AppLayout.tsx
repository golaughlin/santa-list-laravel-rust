import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    children: ReactNode;
}

export default function AppLayout({ title, children }: Props) {
    const { toast } = usePage().flash;

    return (
        <>
            <Head title={title} />

            <div className="min-h-screen bg-stone-50 text-stone-900 dark:bg-stone-950 dark:text-stone-100">
                <header className="bg-red-700 text-white shadow">
                    <div className="mx-auto flex max-w-5xl items-center justify-between gap-4 px-4 py-4">
                        <Link href="/children" className="text-lg font-semibold tracking-tight">
                            Santa&apos;s Dashboard
                        </Link>
                        <nav className="flex gap-4 text-sm">
                            <Link href="/children" className="hover:underline">
                                Children
                            </Link>
                            <Link href="/toys" className="hover:underline">
                                Toys
                            </Link>
                        </nav>
                    </div>
                </header>

                <main className="mx-auto flex max-w-5xl flex-col gap-6 px-4 py-8">
                    {typeof toast === 'string' && (
                        <div className="rounded-md border border-green-300 bg-green-50 px-4 py-3 text-sm text-green-900 dark:border-green-800 dark:bg-green-950 dark:text-green-100">
                            {toast}
                        </div>
                    )}

                    {children}
                </main>
            </div>
        </>
    );
}
