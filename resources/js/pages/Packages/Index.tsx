import { Head, Link, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

interface Package {
    id: number;
    name: string;
    description: string;
    tags: string[];
    version: string;
    laravel_requirement: string;
    license: string | null;
    repository: string | null;
    homepage: string | null;
    documentation: string | null;
    publisher: string | null;
    downloads: number;
    recent_downloads: number;
    last_published_at: string;
}

interface PageLink {
    url: string | null;
    label: string;
    active: boolean;
}

interface Tag {
    slug: string;
    name: string;
    count: number;
}

interface Filters {
    q: string;
    tag: string | null;
    sort: string | null;
}

interface Props {
    packages: {
        data: Package[];
        links: PageLink[];
        from: number | null;
        to: number | null;
        total: number;
    };
    tags: Tag[];
    total: number;
    synced_at: string | null;
    filters: Filters;
}

const sorts = [
    { value: 'relevance', label: 'Best match' },
    { value: 'downloads', label: 'Popular' },
    { value: 'recent', label: 'Recent' },
    { value: 'name', label: 'A–Z' },
];

const monthYear = new Intl.DateTimeFormat('en-GB', { month: 'short', year: 'numeric', timeZone: 'UTC' });
const clock = new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit', timeZone: 'UTC' });
const ordinals = new Intl.PluralRules('en-GB', { type: 'ordinal' });
const suffixes: Record<string, string> = { one: 'st', two: 'nd', few: 'rd', other: 'th' };

function formatDate(value: string): string {
    const date = new Date(value);
    const day = date.getUTCDate();

    return `${day}${suffixes[ordinals.select(day)]} ${monthYear.format(date)}`;
}

function formatTime(value: string): string {
    return `${formatDate(value)}, ${clock.format(new Date(value))}`;
}

const numbers = new Intl.NumberFormat('en', { notation: 'compact', maximumFractionDigits: 1 });

function defaultSort(filters: Filters): string {
    return filters.q.trim() ? 'relevance' : 'downloads';
}

function href(filters: Filters, changes: Partial<Filters>): string {
    const merged = { ...filters, ...changes };
    const params = new URLSearchParams();

    if (merged.q) params.set('q', merged.q);
    if (merged.tag) params.set('tag', merged.tag);
    if (merged.sort && merged.sort !== defaultSort(merged)) params.set('sort', merged.sort);

    const query = params.toString();

    return query ? `/?${query}` : '/';
}

export default function Index({ packages, tags, total, synced_at, filters }: Props) {
    const [q, setQ] = useState(filters.q);
    const navigating = useNavigating();
    const [tagsOpen, setTagsOpen] = useState(false);
    const tagNames = Object.fromEntries(tags.map((tag) => [tag.slug, tag.name]));
    const activeTag = tags.find((tag) => tag.slug === filters.tag);
    const firstRender = useRef(true);

    useEffect(() => {
        if (firstRender.current) {
            firstRender.current = false;
            return;
        }

        const timeout = setTimeout(() => {
            router.get(href(filters, { q }), {}, { preserveState: true, preserveScroll: true, replace: true });
        }, 250);

        return () => clearTimeout(timeout);
        // oxlint-disable-next-line react-hooks/exhaustive-deps -- only a new search term should trigger a visit...
    }, [q]);

    return (
        <>
            <Head
                title={
                    filters.q
                        ? `${filters.q} · Ready for Laravel Rust`
                        : 'Ready for Laravel Rust · Packages for Laravel Rust'
                }
            />

            <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <header className="border-b border-[#19140035] bg-white dark:border-[#3E3E3A] dark:bg-[#161615]">
                    <div className="mx-auto max-w-6xl px-6 pt-10 pb-8">
                        <h1 className="text-2xl font-semibold tracking-tight sm:text-3xl">
                            <Link href="/">Ready for Laravel Rust</Link>
                        </h1>
                        <p className="mt-3 max-w-2xl text-[#706f6c] dark:text-[#A1A09A]">
                            Community packages for{' '}
                            <a
                                href="https://laravel.com/rust"
                                className="font-medium text-[#1b1b18] underline underline-offset-4 dark:text-[#EDEDEC]"
                            >
                                Laravel Rust
                            </a>
                            , straight from crates.io.
                        </p>
                        {synced_at && (
                            <p className="mt-3 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                                <span className="group relative inline-block">
                                    <span
                                        tabIndex={0}
                                        className="cursor-help underline decoration-dotted underline-offset-4 outline-none"
                                        aria-describedby="synced-at-tooltip"
                                    >
                                        Last updated {formatDate(synced_at)}
                                    </span>
                                    <span
                                        id="synced-at-tooltip"
                                        role="tooltip"
                                        className="pointer-events-none invisible absolute top-full left-0 z-10 mt-2 w-max max-w-[calc(100vw-3rem)] rounded-md bg-[#1b1b18] px-3 py-2 text-xs leading-relaxed text-white opacity-0 shadow-lg transition-opacity group-focus-within:visible group-focus-within:opacity-100 group-hover:visible group-hover:opacity-100 dark:bg-[#EDEDEC] dark:text-[#1b1b18]"
                                    >
                                        Synced {formatTime(synced_at)} UTC. Refreshes every two hours.
                                    </span>
                                </span>
                            </p>
                        )}

                        <label className="relative mt-6 block">
                            <span className="sr-only">Search packages</span>
                            <SearchIcon className="pointer-events-none absolute top-1/2 left-4 size-5 -translate-y-1/2 text-[#706f6c]" />
                            <input
                                type="search"
                                value={q}
                                onChange={(event) => setQ(event.target.value)}
                                placeholder={`Search ${total} packages`}
                                autoFocus
                                className="w-full rounded-lg border border-[#19140035] bg-[#FDFDFC] py-3.5 pr-4 pl-12 text-base shadow-sm outline-none placeholder:text-[#706f6c] focus:border-[#F53003] focus:ring-2 focus:ring-[#F53003]/20 dark:border-[#3E3E3A] dark:bg-[#0a0a0a]"
                            />
                        </label>
                    </div>
                </header>

                <div className="mx-auto grid max-w-6xl gap-8 px-6 py-8 lg:grid-cols-[220px_1fr]">
                    <aside className="min-w-0 lg:sticky lg:top-6 lg:max-h-[calc(100vh-3rem)] lg:self-start lg:overflow-y-auto">
                        <button
                            type="button"
                            onClick={() => setTagsOpen((open) => !open)}
                            aria-expanded={tagsOpen}
                            aria-controls="tag-list"
                            className="flex w-full items-center justify-between rounded-lg border border-[#19140035] bg-white px-4 py-3 text-left text-sm lg:hidden dark:border-[#3E3E3A] dark:bg-[#161615]"
                        >
                            <span>
                                <span className="text-[#706f6c] dark:text-[#A1A09A]">Tag: </span>
                                <span className="font-medium">{activeTag?.name ?? 'All packages'}</span>
                            </span>
                            <ChevronIcon
                                className={`size-4 text-[#706f6c] transition-transform ${tagsOpen ? 'rotate-180' : ''}`}
                            />
                        </button>
                        <h2 className="mb-4 hidden h-8 items-center text-xs font-semibold tracking-wide text-[#706f6c] uppercase lg:flex">
                            Tags
                        </h2>
                        <nav
                            id="tag-list"
                            className={`${tagsOpen ? 'flex' : 'hidden'} mt-3 flex-wrap gap-2 lg:mt-0 lg:flex lg:flex-col lg:flex-nowrap lg:gap-0.5`}
                        >
                            <TagLink
                                href={href(filters, { tag: null })}
                                active={!filters.tag}
                                label="All packages"
                                count={total}
                                onClick={() => setTagsOpen(false)}
                            />
                            {tags.map((tag) => (
                                <TagLink
                                    key={tag.slug}
                                    href={href(filters, { tag: tag.slug })}
                                    active={filters.tag === tag.slug}
                                    label={tag.name}
                                    count={tag.count}
                                    onClick={() => setTagsOpen(false)}
                                />
                            ))}
                        </nav>
                    </aside>

                    <main className="min-w-0">
                        <div className="mb-4 flex min-h-8 flex-wrap items-center justify-between gap-3">
                            <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                                {packages.total === 0
                                    ? 'No packages found'
                                    : `${packages.from}–${packages.to} of ${packages.total} ${packages.total === 1 ? 'package' : 'packages'}`}
                                {activeTag && <> tagged {activeTag.name}</>}
                                {filters.q && <> matching “{filters.q}”</>}
                            </p>
                            <nav
                                aria-label="Sort packages"
                                className="inline-flex rounded-lg bg-black/5 p-0.5 text-sm dark:bg-white/10"
                            >
                                {sorts
                                    .filter((sort) => sort.value !== 'relevance' || filters.q.trim())
                                    .map((sort) => {
                                        const active = (filters.sort ?? defaultSort(filters)) === sort.value;

                                        return (
                                            <Link
                                                key={sort.value}
                                                href={href(filters, { sort: sort.value })}
                                                preserveState
                                                preserveScroll
                                                aria-current={active ? 'true' : undefined}
                                                className={`rounded-md px-3 py-1 font-medium transition-colors ${
                                                    active
                                                        ? 'bg-white text-[#1b1b18] shadow-sm dark:bg-[#161615] dark:text-[#EDEDEC]'
                                                        : 'text-[#706f6c] hover:text-[#1b1b18] dark:text-[#A1A09A] dark:hover:text-[#EDEDEC]'
                                                }`}
                                            >
                                                {sort.label}
                                            </Link>
                                        );
                                    })}
                            </nav>
                        </div>

                        {navigating && packages.data.length === 0 ? (
                            <PackageSkeletons />
                        ) : packages.data.length === 0 ? (
                            <div className="rounded-lg border border-dashed border-[#19140035] p-12 text-center text-[#706f6c] dark:border-[#3E3E3A]">
                                No packages match. Try different keywords, pick another tag, or{' '}
                                <Link href="/" className="font-medium text-[#F53003] underline underline-offset-4">
                                    browse every package
                                </Link>
                                .
                            </div>
                        ) : (
                            <ul
                                aria-busy={navigating || undefined}
                                className={`divide-y divide-[#19140035] overflow-hidden rounded-lg border border-[#19140035] bg-white dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615] ${
                                    navigating ? 'skeleton' : ''
                                }`}
                            >
                                {packages.data.map((pkg) => (
                                    <PackageRow key={pkg.id} pkg={pkg} filters={filters} tagNames={tagNames} />
                                ))}
                            </ul>
                        )}

                        <Pagination links={packages.links} />
                    </main>
                </div>
            </div>
        </>
    );
}

/** Whether an Inertia visit has been running long enough to show placeholders... */
function useNavigating(delay = 150): boolean {
    const [navigating, setNavigating] = useState(false);

    useEffect(() => {
        let timeout: ReturnType<typeof setTimeout> | undefined;
        const removeStart = router.on('start', () => {
            timeout = setTimeout(() => setNavigating(true), delay);
        });
        const removeFinish = router.on('finish', () => {
            clearTimeout(timeout);
            setNavigating(false);
        });

        return () => {
            clearTimeout(timeout);
            removeStart();
            removeFinish();
        };
    }, [delay]);

    return navigating;
}

function PackageSkeletons() {
    return (
        <ul
            aria-busy="true"
            aria-label="Loading packages"
            className="divide-y divide-[#19140035] overflow-hidden rounded-lg border border-[#19140035] bg-white dark:divide-[#3E3E3A] dark:border-[#3E3E3A] dark:bg-[#161615]"
        >
            {[0, 1, 2, 3, 4, 5].map((row) => (
                <li key={row} className="animate-pulse p-5">
                    <div className="flex items-center justify-between gap-4">
                        <div className="flex items-center gap-2">
                            <div className="h-4 w-44 rounded bg-black/10 dark:bg-white/10" />
                            <div className="h-3.5 w-12 rounded bg-black/5 dark:bg-white/5" />
                        </div>
                        <div className="h-3.5 w-36 rounded bg-black/5 dark:bg-white/5" />
                    </div>
                    <div className="mt-3 h-3.5 w-11/12 rounded bg-black/5 dark:bg-white/5" />
                    <div className="mt-2 h-3.5 w-2/3 rounded bg-black/5 dark:bg-white/5" />
                    <div className="mt-4 flex gap-3">
                        <div className="h-5 w-16 rounded-full bg-[#F53003]/8" />
                        <div className="h-5 w-20 rounded-full bg-[#F53003]/8" />
                        <div className="h-5 w-28 rounded bg-black/5 dark:bg-white/5" />
                    </div>
                </li>
            ))}
        </ul>
    );
}

function PackageRow({ pkg, filters, tagNames }: { pkg: Package; filters: Filters; tagNames: Record<string, string> }) {
    return (
        <li className="p-5">
            <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                <div className="flex flex-wrap items-baseline gap-x-2">
                    <a
                        href={`https://crates.io/crates/${pkg.name}`}
                        className="font-mono text-base font-semibold hover:text-[#F53003]"
                    >
                        {pkg.name}
                    </a>
                    <span className="font-mono text-sm text-[#706f6c]">v{pkg.version}</span>
                </div>
                <div className="flex items-center gap-4 text-sm text-[#706f6c] dark:text-[#A1A09A]">
                    <span title={`${pkg.downloads.toLocaleString('en')} downloads`}>
                        {numbers.format(pkg.downloads)} downloads
                    </span>
                    <span>{formatDate(pkg.last_published_at)}</span>
                </div>
            </div>

            {pkg.description && (
                <p className="mt-1.5 truncate text-sm text-[#484843] dark:text-[#A1A09A]">
                    <span>{pkg.description}</span>
                </p>
            )}

            <div className="mt-3 flex min-h-5 flex-wrap items-center gap-x-4 gap-y-2 text-xs sm:flex-nowrap sm:overflow-hidden sm:*:shrink-0 text-[#706f6c]">
                {pkg.tags.slice(0, 3).map((tag) => (
                    <Link
                        key={tag}
                        href={href(filters, { tag })}
                        preserveScroll
                        className="rounded-full bg-[#F53003]/8 px-2 py-0.5 font-medium text-[#c22400] hover:bg-[#F53003]/15 dark:text-[#FF4433]"
                    >
                        {tagNames[tag] ?? tag}
                    </Link>
                ))}
                {pkg.tags.length > 3 && (
                    <span
                        title={pkg.tags
                            .slice(3)
                            .map((tag) => tagNames[tag] ?? tag)
                            .join(', ')}
                        className="font-medium"
                    >
                        +{pkg.tags.length - 3}
                    </span>
                )}
                <span className="truncate font-mono sm:shrink!">laravel-rust {pkg.laravel_requirement}</span>
                {pkg.publisher && <span className="truncate sm:shrink!">by {pkg.publisher}</span>}
                {pkg.repository && (
                    <a
                        href={pkg.repository}
                        className="underline underline-offset-2 hover:text-[#1b1b18] dark:hover:text-white"
                    >
                        Repository
                    </a>
                )}
                <a
                    href={pkg.documentation ?? `https://docs.rs/${pkg.name}`}
                    className="underline underline-offset-2 hover:text-[#1b1b18] dark:hover:text-white"
                >
                    Docs
                </a>
            </div>
        </li>
    );
}

function TagLink({
    href,
    active,
    label,
    count,
    onClick,
}: {
    href: string;
    active: boolean;
    label: string;
    count: number;
    onClick: () => void;
}) {
    return (
        <Link
            href={href}
            onClick={onClick}
            preserveScroll
            className={`flex items-center justify-between gap-2 rounded-full border px-3 py-1.5 text-sm whitespace-nowrap lg:gap-3 lg:rounded-md lg:px-2.5 ${
                active
                    ? 'border-[#1b1b18] bg-[#1b1b18] text-white dark:border-[#EDEDEC] dark:bg-[#EDEDEC] dark:text-[#1b1b18]'
                    : 'border-[#19140035] bg-white text-[#484843] hover:bg-black/5 lg:border-transparent lg:bg-transparent dark:border-[#3E3E3A] dark:bg-[#161615] dark:text-[#A1A09A] dark:hover:bg-white/5 lg:dark:border-transparent lg:dark:bg-transparent'
            }`}
        >
            <span>{label}</span>
            <span className={active ? 'opacity-70' : 'text-[#706f6c]'}>{count}</span>
        </Link>
    );
}

function Pagination({ links }: { links: PageLink[] }) {
    if (links.length <= 3) {
        return null;
    }

    return (
        <nav className="mt-6 flex flex-wrap justify-center gap-1">
            {links.map((link, index) => {
                const label = link.label.replace('&laquo;', '←').replace('&raquo;', '→');
                const classes = `min-w-9 rounded-md px-3 py-1.5 text-center text-sm ${
                    link.active
                        ? 'bg-[#1b1b18] text-white dark:bg-[#EDEDEC] dark:text-[#1b1b18]'
                        : 'text-[#484843] dark:text-[#A1A09A]'
                }`;

                return link.url ? (
                    <Link key={index} href={link.url} className={`${classes} hover:bg-black/5 dark:hover:bg-white/5`}>
                        {label}
                    </Link>
                ) : (
                    <span key={index} className={`${classes} opacity-40`}>
                        {label}
                    </span>
                );
            })}
        </nav>
    );
}

function ChevronIcon({ className }: { className?: string }) {
    return (
        <svg className={className} viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.75" aria-hidden>
            <path d="m5 7.5 5 5 5-5" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
    );
}

function SearchIcon({ className }: { className?: string }) {
    return (
        <svg className={className} viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.75" aria-hidden>
            <circle cx="9" cy="9" r="6" />
            <path d="m17 17-3.5-3.5" strokeLinecap="round" />
        </svg>
    );
}
