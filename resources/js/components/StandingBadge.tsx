import type { Standing } from '../types/child';

export default function StandingBadge({ standing }: { standing: Standing }) {
    const styles =
        standing === 'nice'
            ? 'bg-green-100 text-green-800 dark:bg-green-900 dark:text-green-100'
            : 'bg-red-100 text-red-800 dark:bg-red-900 dark:text-red-100';

    return (
        <span className={`inline-flex rounded-full px-2.5 py-0.5 text-xs font-medium ${styles}`}>
            {standing === 'nice' ? 'Nice' : 'Naughty'}
        </span>
    );
}
